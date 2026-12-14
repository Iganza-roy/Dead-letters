use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::letter::Letter;

pub fn load_or_create(path: &Path, initial_letters: Vec<Letter>) -> io::Result<Vec<Letter>> {
    if path.exists() {
        return load_letters(path);
    }

    save_letters(path, &initial_letters)?;
    Ok(initial_letters)
}

pub fn load_letters(path: &Path) -> io::Result<Vec<Letter>> {
    let json = fs::read_to_string(path)?;
    serde_json::from_str(&json).map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
}

pub fn save_letters(path: &Path, letters: &[Letter]) -> io::Result<()> {
    let json = serde_json::to_string_pretty(letters)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    fs::write(path, json)
}

pub fn create_backup(archive_path: &Path, backup_path: &Path) -> io::Result<u64> {
    fs::copy(archive_path, backup_path)
}

pub fn restore_backup(backup_path: &Path, archive_path: &Path) -> io::Result<Vec<Letter>> {
    let letters = load_letters(backup_path)?;
    save_letters(archive_path, &letters)?;
    Ok(letters)
}

pub fn export_letter(letter: &Letter, directory: &Path) -> io::Result<PathBuf> {
    fs::create_dir_all(directory)?;

    let filename = format!("letter_{}_{}.txt", letter.id, safe_filename(&letter.title));
    let path = directory.join(filename);
    fs::write(&path, format_letter(letter))?;
    Ok(path)
}

pub fn export_all(letters: &[Letter], directory: &Path) -> io::Result<Vec<PathBuf>> {
    letters
        .iter()
        .map(|letter| export_letter(letter, directory))
        .collect()
}

fn safe_filename(title: &str) -> String {
    let slug: String = title
        .chars()
        .map(|character| {
            if character.is_alphanumeric() {
                character.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    let slug = slug.trim_matches('-');

    if slug.is_empty() {
        "untitled".to_string()
    } else {
        slug.to_string()
    }
}

fn format_letter(letter: &Letter) -> String {
    let recipient = letter.recipient.as_deref().unwrap_or("None");
    let tags = if letter.tags.is_empty() {
        "None".to_string()
    } else {
        letter.tags.join(", ")
    };

    format!(
        "DEAD LETTERS\n\
         ============\n\
         ID: {}\n\
         Title: {}\n\
         Recipient: {}\n\
         Category: {}\n\
         Date created: {}\n\
         Status: {}\n\
         Favorite: {}\n\
         Tags: {}\n\
         \n\
         Message\n\
         -------\n\
         {}\n",
        letter.id,
        letter.title,
        recipient,
        letter.category,
        letter.date_created,
        letter.status.label(),
        if letter.is_favorite { "Yes" } else { "No" },
        tags,
        letter.message
    )
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::time::{SystemTime, UNIX_EPOCH};

    use crate::letter::{ArchiveStatus, Letter};

    use super::{create_backup, export_all, load_letters, restore_backup, save_letters};

    fn temporary_directory() -> PathBuf {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock should be after Unix epoch")
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "dead-letters-test-{}-{}",
            std::process::id(),
            timestamp
        ));
        fs::create_dir_all(&path).expect("temporary directory should be created");
        path
    }

    fn sample_letter() -> Letter {
        Letter {
            id: 7,
            title: "A quiet / memory".to_string(),
            recipient: Some("Myself".to_string()),
            category: "Memories".to_string(),
            date_created: "2026-12-14".to_string(),
            message: "I remember this clearly.".to_string(),
            is_favorite: true,
            status: ArchiveStatus::Sealed,
            tags: vec!["personal".to_string()],
        }
    }

    fn remove_test_directory(path: &Path) {
        fs::remove_dir_all(path).expect("test files should be cleaned up");
    }

    #[test]
    fn json_save_and_load_preserve_letter_data() {
        let directory = temporary_directory();
        let archive_path = directory.join("letters.json");
        let letters = vec![sample_letter()];

        save_letters(&archive_path, &letters).expect("archive should save");
        let loaded = load_letters(&archive_path).expect("archive should load");

        assert_eq!(loaded[0].title, letters[0].title);
        assert_eq!(loaded[0].tags, letters[0].tags);
        assert_eq!(loaded[0].status, letters[0].status);
        assert!(loaded[0].is_favorite);

        remove_test_directory(&directory);
    }

    #[test]
    fn restore_replaces_archive_with_valid_backup() {
        let directory = temporary_directory();
        let archive_path = directory.join("letters.json");
        let backup_path = directory.join("letters.json.bak");
        let original = vec![sample_letter()];

        save_letters(&archive_path, &original).expect("archive should save");
        create_backup(&archive_path, &backup_path).expect("backup should be created");
        save_letters(&archive_path, &[]).expect("archive should be emptied");

        let restored =
            restore_backup(&backup_path, &archive_path).expect("backup should be restored");

        assert_eq!(restored.len(), 1);
        assert_eq!(restored[0].title, original[0].title);
        assert_eq!(load_letters(&archive_path).unwrap().len(), 1);

        remove_test_directory(&directory);
    }

    #[test]
    fn invalid_backup_does_not_replace_archive() {
        let directory = temporary_directory();
        let archive_path = directory.join("letters.json");
        let backup_path = directory.join("letters.json.bak");
        let original = vec![sample_letter()];

        save_letters(&archive_path, &original).expect("archive should save");
        fs::write(&backup_path, "not valid JSON").expect("invalid backup should be written");

        assert!(restore_backup(&backup_path, &archive_path).is_err());
        assert_eq!(
            load_letters(&archive_path).unwrap()[0].title,
            original[0].title
        );

        remove_test_directory(&directory);
    }

    #[test]
    fn export_all_writes_readable_text_with_safe_filenames() {
        let directory = temporary_directory();
        let export_directory = directory.join("exports");
        let letters = vec![sample_letter()];

        let paths = export_all(&letters, &export_directory).expect("letter should export");
        let content = fs::read_to_string(&paths[0]).expect("export should be readable");

        assert_eq!(paths.len(), 1);
        assert!(
            paths[0]
                .file_name()
                .unwrap()
                .to_string_lossy()
                .contains("a-quiet---memory")
        );
        assert!(content.contains("Title: A quiet / memory"));
        assert!(content.contains("I remember this clearly."));
        assert!(content.contains("Tags: personal"));

        remove_test_directory(&directory);
    }
}
