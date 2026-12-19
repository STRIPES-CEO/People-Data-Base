use std::io::{self, Write};
use std::process::Command;

struct Person {
    name: String,
    age: u32,
}

fn add_person(people: &mut Vec<Person>, name: String, age: u32) {
    let new_person = Person { name, age };
    people.push(new_person);
}

fn print_welcome_message() {
    println!("Welcome to the Person Database");
    println!("For help use /help");
}

fn help_screen() {
    println!("Available commands:");
    println!("/add - Add a new person");
    println!("/list - List all people");
    println!("/search - Search for a person (not implemented yet)");
    println!("/clear - Clear the screen");
    println!("/exit - Exit the program");
}

fn main() {
    let mut people = Vec::new();

    print_welcome_message();

    loop {
        print!("> ");
        io::stdout().flush().unwrap();

        let mut choice = String::new();

        io::stdin()
            .read_line(&mut choice)
            .expect("Failed to read input");

        let choice = choice.trim();

        if choice == "/help" {
            help_screen();

        } else if choice == "/add" {
            let mut name = String::new();
            let mut age_str = String::new();

            println!("Enter name:");
            io::stdin()
                .read_line(&mut name)
                .expect("Failed to read input");

            println!("Enter age:");
            io::stdin()
                .read_line(&mut age_str)
                .expect("Failed to read input");

            let age: u32 = match age_str.trim().parse() {
                Ok(age) => age,
                Err(_) => {
                    println!("Invalid age. Please enter a number.");
                    continue;
                }
            };

            add_person(&mut people, name.trim().to_string(), age);
            println!("Person added!");

        } else if choice == "/list" {
            for person in &people {
                println!("Name: {}, Age: {}", person.name, person.age);
            }

        } else if choice == "/clear" {
            Command::new("cmd")
            .args(["/C", "cls"])
            .status()
            .expect("Failed to clear terminal");

        } else if choice == "/exit" {
            println!("Exiting the program.");
            break;

        } else if choice == "/search" {
            println!("Search functionality is not implemented yet.");

        } else {
            println!("Unknown command. For help use /help");
        }
    }
}
