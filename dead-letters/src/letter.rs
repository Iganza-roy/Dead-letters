use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ArchiveStatus {
    Draft,
    Sealed,
    Archived,
}

impl Default for ArchiveStatus {
    fn default() -> Self {
        Self::Draft
    }
}

impl ArchiveStatus {
    pub fn label(self) -> &'static str {
        match self {
            Self::Draft => "Draft",
            Self::Sealed => "Sealed",
            Self::Archived => "Archived",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArchiveSort {
    Newest,
    Oldest,
    Title,
    Category,
}

impl ArchiveSort {
    pub fn label(self) -> &'static str {
        match self {
            Self::Newest => "Newest first",
            Self::Oldest => "Oldest first",
            Self::Title => "Title",
            Self::Category => "Category",
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Letter {
    pub id: u64,
    pub title: String,
    pub recipient: Option<String>,
    pub category: String,
    pub date_created: String,
    pub message: String,
    #[serde(default)]
    pub is_favorite: bool,
    #[serde(default)]
    pub status: ArchiveStatus,
    #[serde(default)]
    pub tags: Vec<String>,
}

impl Letter {
    pub fn set_title(&mut self, title: &str) -> bool {
        if title.trim().is_empty() {
            return false;
        }

        self.title = title.trim().to_string();
        true
    }

    pub fn set_recipient(&mut self, recipient: &str) {
        let recipient = recipient.trim();

        self.recipient = if recipient.is_empty() {
            None
        } else {
            Some(recipient.to_string())
        };
    }

    pub fn set_category(&mut self, category: &str) -> bool {
        if category.trim().is_empty() {
            return false;
        }

        self.category = category.trim().to_string();
        true
    }

    pub fn set_message(&mut self, message: &str) -> bool {
        if message.trim().is_empty() {
            return false;
        }

        self.message = message.trim().to_string();
        true
    }

    pub fn toggle_favorite(&mut self) {
        self.is_favorite = !self.is_favorite;
    }

    pub fn favorite_marker(&self) -> &'static str {
        if self.is_favorite { "*" } else { "" }
    }

    pub fn add_tag(&mut self, tag: &str) -> bool {
        let tag = tag.trim();
        if tag.is_empty() || self.has_tag(tag) {
            return false;
        }

        self.tags.push(tag.to_string());
        true
    }

    pub fn remove_tag(&mut self, tag: &str) -> bool {
        let tag = tag.trim();
        if let Some(index) = self
            .tags
            .iter()
            .position(|existing| existing.eq_ignore_ascii_case(tag))
        {
            self.tags.remove(index);
            true
        } else {
            false
        }
    }

    pub fn has_tag(&self, tag: &str) -> bool {
        self.tags
            .iter()
            .any(|existing| existing.eq_ignore_ascii_case(tag.trim()))
    }
}

pub fn sorted_letters(letters: &[Letter], sort: ArchiveSort) -> Vec<&Letter> {
    let mut sorted: Vec<&Letter> = letters.iter().collect();

    sorted.sort_by(|left, right| {
        let by_id = || left.id.cmp(&right.id);
        match sort {
            ArchiveSort::Newest => right
                .date_created
                .cmp(&left.date_created)
                .then_with(|| right.id.cmp(&left.id)),
            ArchiveSort::Oldest => left.date_created.cmp(&right.date_created).then_with(by_id),
            ArchiveSort::Title => left
                .title
                .to_lowercase()
                .cmp(&right.title.to_lowercase())
                .then_with(by_id),
            ArchiveSort::Category => left
                .category
                .to_lowercase()
                .cmp(&right.category.to_lowercase())
                .then_with(by_id),
        }
    });

    sorted
}

#[cfg(test)]
mod tests {
    use super::{ArchiveSort, ArchiveStatus, Letter, sorted_letters};

    fn sample_letter() -> Letter {
        Letter {
            id: 1,
            title: "Original title".to_string(),
            recipient: Some("An old friend".to_string()),
            category: "Never Said".to_string(),
            date_created: "2026-11-20".to_string(),
            message: "Original message".to_string(),
            is_favorite: false,
            status: ArchiveStatus::Draft,
            tags: Vec::new(),
        }
    }

    #[test]
    fn updates_title_category_and_message() {
        let mut letter = sample_letter();

        assert!(letter.set_title("  Updated title  "));
        assert!(letter.set_category("Memories"));
        assert!(letter.set_message("Updated message"));

        assert_eq!(letter.title, "Updated title");
        assert_eq!(letter.category, "Memories");
        assert_eq!(letter.message, "Updated message");
    }

    #[test]
    fn rejects_empty_required_fields() {
        let mut letter = sample_letter();

        assert!(!letter.set_title("  "));
        assert!(!letter.set_category(""));
        assert!(!letter.set_message(""));

        assert_eq!(letter.title, "Original title");
        assert_eq!(letter.category, "Never Said");
        assert_eq!(letter.message, "Original message");
    }

    #[test]
    fn clears_an_empty_recipient() {
        let mut letter = sample_letter();

        letter.set_recipient("  ");

        assert_eq!(letter.recipient, None);
    }

    #[test]
    fn toggles_favorite_state() {
        let mut letter = sample_letter();

        assert!(!letter.is_favorite);
        letter.toggle_favorite();
        assert!(letter.is_favorite);
        assert_eq!(letter.favorite_marker(), "*");

        letter.toggle_favorite();
        assert!(!letter.is_favorite);
        assert_eq!(letter.favorite_marker(), "");
    }

    #[test]
    fn archive_status_has_readable_labels() {
        assert_eq!(ArchiveStatus::Draft.label(), "Draft");
        assert_eq!(ArchiveStatus::Sealed.label(), "Sealed");
        assert_eq!(ArchiveStatus::Archived.label(), "Archived");
    }

    #[test]
    fn tags_are_trimmed_case_insensitive_and_removable() {
        let mut letter = sample_letter();

        assert!(letter.add_tag("  Important "));
        assert!(!letter.add_tag("important"));
        assert!(!letter.add_tag("  "));
        assert!(letter.has_tag("IMPORTANT"));
        assert!(letter.remove_tag("important"));
        assert!(!letter.has_tag("important"));
    }

    #[test]
    fn sorts_letters_by_requested_order() {
        let mut older = sample_letter();
        older.id = 1;
        older.title = "Zebra".to_string();
        older.category = "Memories".to_string();
        older.date_created = "2026-01-01".to_string();

        let mut newer = sample_letter();
        newer.id = 2;
        newer.title = "apple".to_string();
        newer.category = "Confessions".to_string();
        newer.date_created = "2026-12-01".to_string();

        let letters = vec![older, newer];

        assert_eq!(sorted_letters(&letters, ArchiveSort::Newest)[0].id, 2);
        assert_eq!(sorted_letters(&letters, ArchiveSort::Oldest)[0].id, 1);
        assert_eq!(sorted_letters(&letters, ArchiveSort::Title)[0].id, 2);
        assert_eq!(sorted_letters(&letters, ArchiveSort::Category)[0].id, 2);
    }
}
