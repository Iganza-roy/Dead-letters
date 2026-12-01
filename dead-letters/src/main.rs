mod letter;

use std::io::{self, Write};

use letter::Letter;

fn main() {
    let mut letters = vec![Letter {
        id: 1,
        title: String::from("Words I Kept"),
        recipient: Some(String::from("An old friend")),
        category: String::from("Never Said"),
        date_created: String::from("2026-11-20"),
        message: String::from("There are things I wish I had said."),
    }];

    println!("DEAD LETTERS");
    println!("============");
    println!("Letter #1");
    println!("Title: {}", letters[0].title);

    edit_letter(&mut letters);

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
    println!("Letter #{}", letter.id);
    println!("Title: {}", letter.title);

    match &letter.recipient {
        Some(recipient) => println!("Recipient: {}", recipient),
        None => println!("Recipient: None"),
    }

    println!("Category: {}", letter.category);
    println!("Date: {}", letter.date_created);
    println!("Message: {}", letter.message);
}
