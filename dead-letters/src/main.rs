mod letter;

use std::io::{self, Write};

use letter::{ArchiveStatus, Letter};

fn main() {
    let mut letters = vec![Letter {
        id: 1,
        title: String::from("Words I Kept"),
        recipient: Some(String::from("An old friend")),
        category: String::from("Never Said"),
        date_created: String::from("2026-11-20"),
        message: String::from("There are things I wish I had said."),
        is_favorite: false,
        status: ArchiveStatus::Draft,
    }];

    println!("DEAD LETTERS");
    println!("============");
    print_letter(&letters[0]);

    edit_letter(&mut letters);
    toggle_favorite(&mut letters);
    change_archive_status(&mut letters);
    show_favorites(&letters);

    println!("\nUpdated letter:");
    print_letter(&letters[0]);
}

fn read_line(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout()
        .flush()
        .expect("Could not flush terminal output");

    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Could not read terminal input");
    input.trim().to_string()
}

fn edit_letter(letters: &mut [Letter]) {
    let id = read_line("\nEnter the letter ID to edit (or press Enter to cancel): ");

    if id.is_empty() {
        println!("Editing cancelled.");
        return;
    }

    let id: u64 = match id.parse() {
        Ok(id) => id,
        Err(_) => {
            println!("Please enter a valid numeric letter ID.");
            return;
        }
    };

    let letter = match letters.iter_mut().find(|letter| letter.id == id) {
        Some(letter) => letter,
        None => {
            println!("No letter found with ID {}.", id);
            return;
        }
    };

    println!("\n1. Title");
    println!("2. Recipient");
    println!("3. Category");
    println!("4. Message");
    println!("5. Cancel");

    let choice = read_line("Choose a field to edit: ");

    match choice.as_str() {
        "1" => {
            let title = read_line("New title: ");
            if letter.set_title(&title) {
                println!("Title updated.");
            } else {
                println!("The title cannot be empty.");
            }
        }
        "2" => {
            let recipient = read_line("New recipient (leave blank for none): ");
            letter.set_recipient(&recipient);
            println!("Recipient updated.");
        }
        "3" => {
            let category = read_line("New category: ");
            if letter.set_category(&category) {
                println!("Category updated.");
            } else {
                println!("The category cannot be empty.");
            }
        }
        "4" => {
            let message = read_line("New message: ");
            if letter.set_message(&message) {
                println!("Message updated.");
            } else {
                println!("The message cannot be empty.");
            }
        }
        "5" => println!("Editing cancelled."),
        _ => println!("Invalid selection."),
    }
}

fn print_letter(letter: &Letter) {
    println!("{}Letter #{}", letter.favorite_marker(), letter.id);
    println!("Title: {}", letter.title);

    match &letter.recipient {
        Some(recipient) => println!("Recipient: {}", recipient),
        None => println!("Recipient: None"),
    }

    println!("Category: {}", letter.category);
    println!("Date: {}", letter.date_created);
    println!("Status: {}", letter.status.label());
    println!("Message: {}", letter.message);
}

fn toggle_favorite(letters: &mut [Letter]) {
    let id = read_line("\nEnter a letter ID to toggle favorite (or press Enter to cancel): ");

    if id.is_empty() {
        println!("Favorite action cancelled.");
        return;
    }

    let id: u64 = match id.parse() {
        Ok(id) => id,
        Err(_) => {
            println!("Please enter a valid numeric letter ID.");
            return;
        }
    };

    match letters.iter_mut().find(|letter| letter.id == id) {
        Some(letter) => {
            letter.toggle_favorite();
            if letter.is_favorite {
                println!("Letter #{} added to favorites.", letter.id);
            } else {
                println!("Letter #{} removed from favorites.", letter.id);
            }
        }
        None => println!("No letter found with ID {}.", id),
    }
}

fn show_favorites(letters: &[Letter]) {
    println!("\nFAVORITE LETTERS");
    println!("================");

    let favorites: Vec<&Letter> = letters.iter().filter(|letter| letter.is_favorite).collect();

    if favorites.is_empty() {
        println!("No favorite letters yet.");
        return;
    }

    for letter in favorites {
        println!(
            "{} Letter #{} - {}",
            letter.favorite_marker(),
            letter.id,
            letter.title
        );
    }
}

fn change_archive_status(letters: &mut [Letter]) {
<<<<<<< HEAD
    let id =
        read_line("\nEnter a letter ID to change its archive status (or press Enter to cancel): ");
=======
    let id = read_line("\nEnter a letter ID to change its archive status (or press Enter to cancel): ");
>>>>>>> b525841e1813fea42c51c9a8eb044f5d6a461649

    if id.is_empty() {
        println!("Status change cancelled.");
        return;
    }

    let id: u64 = match id.parse() {
        Ok(id) => id,
        Err(_) => {
            println!("Please enter a valid numeric letter ID.");
            return;
        }
    };

    let letter = match letters.iter_mut().find(|letter| letter.id == id) {
        Some(letter) => letter,
        None => {
            println!("No letter found with ID {}.", id);
            return;
        }
    };

    println!("\nCurrent status: {}", letter.status.label());
    println!("1. Draft");
    println!("2. Sealed");
    println!("3. Archived");
    println!("4. Cancel");

    let choice = read_line("Choose a status: ");
    let status = match choice.as_str() {
        "1" => ArchiveStatus::Draft,
        "2" => ArchiveStatus::Sealed,
        "3" => ArchiveStatus::Archived,
        "4" => {
            println!("Status change cancelled.");
            return;
        }
        _ => {
            println!("Invalid selection.");
            return;
        }
    };

    letter.status = status;
<<<<<<< HEAD
    println!(
        "Letter #{} status changed to {}.",
        letter.id,
        letter.status.label()
    );
=======
    println!("Letter #{} status changed to {}.", letter.id, letter.status.label());
>>>>>>> b525841e1813fea42c51c9a8eb044f5d6a461649
}
