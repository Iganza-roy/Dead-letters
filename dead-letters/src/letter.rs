#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArchiveStatus {
    Draft,
    Sealed,
    Archived,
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

#[derive(Debug)]
pub struct Letter {
    pub id: u64,
    pub title: String,
    pub recipient: Option<String>,
    pub category: String,
    pub date_created: String,
    pub message: String,
    pub is_favorite: bool,
    pub status: ArchiveStatus,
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
}

#[cfg(test)]
mod tests {
    use super::{ArchiveStatus, Letter};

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
}
