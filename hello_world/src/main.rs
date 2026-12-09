// call inquire lib to help create interactive selection on terminals with error handler
use inquire::{InquireError, Select};
// call strum, fmt lib for help displaying and formatting the enum
use strum::{Display, EnumIter, IntoEnumIterator};
use std::fmt;

// create enum for selection menu
#[derive(Debug, Clone, Copy, Display, EnumIter)]
enum Selection {
    #[strum(serialize = "Regular Comments")]
    RegularComments,

    #[strum(serialize = "Documentation Comments")]
    DocumentationComments,

    #[strum(serialize = "Debug Formatted Prints")]
    DebugFormattedPrints,

    #[strum(serialize = "Display Formatted Prints")]
    DisplayFormattedPrints,

    #[strum(serialize = "Formatted Prints")]
    FormattedPrints,

    #[strum(serialize = "Back To Menu")]
    Back,

    #[strum(serialize = "Exit")]
    Exit,
}

//create enum for after selection menu
#[derive(Debug, Clone, Copy, Display, EnumIter)]
enum AfterSelection {
    #[strum(serialize = "Back To Menu")]
    Back,

    #[strum(serialize = "Exit")]
    Exit,
}

// create a struct for helping numbering the enum
struct OptionNumber<T> {
    number: usize,
    item: T,
}

// a struct implementation for format displaying enum and it's number
impl<T: fmt::Display> fmt::Display for OptionNumber<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}. {}", self.number, self.item)
    }
}

// Flexible function for show selection with validation input from enum and it's number
fn show_select_validation<T>(title: &str) -> Result<T, InquireError>
where
    T: IntoEnumIterator + fmt::Display + Copy,
{
    //create a number iteration for selection list
    let list: Vec<OptionNumber<T>> = T::iter()
        .enumerate()
        .map(|(i, item)| OptionNumber { number: i + 1, item })
        .collect();

    //create interactive selection list with number in terminal and validating the input 
    let selection = Select::new(title, list)
        .with_vim_mode(false)
        .with_help_message("Type a number only!")
        .with_scorer(&|input, _option, string_value, _idx| {
            let input_typing = input.trim();
            if input_typing.is_empty() {
                return Some(0);
            }
    
            if !input_typing.chars().all(|c| c.is_ascii_digit()) {
                return None;
            }
            
            if string_value.starts_with(&format!("{}.", input_typing)) {
                Some(100)
            } else {
                None
            }
        })
        .prompt()?;

    Ok(selection.item)
}

// Error handler
fn error_handler(err: InquireError) {
    match err {
        InquireError::OperationCanceled => {
            eprintln!("\nMenu canceled (Esc).");
        }
        InquireError::OperationInterrupted => {
            eprintln!("\nMenu interrupted (Ctrl+C).");
        }
        InquireError::IO(io_err) => {
            eprintln!("\nFailed to read input: {}", io_err);
        }
        other => {
            eprintln!("\nSystem failed: {}", other);
        }
    }
}

// Helper function to ask Back or Exit after running a feature
fn offer_after_selection() -> bool {
    //create a interactive after selection menu
    match show_select_validation::<AfterSelection>("Back to menu ? (move up & down or type a number):") {
        Ok(AfterSelection::Back) => true,   // Continue main loop
        Ok(AfterSelection::Exit) => false, // Break main loop
        Err(err) => {
            error_handler(err);
            false
        }
    }
}

#[path="comments.rs"]
mod comments;

#[path="debug.rs"]
mod debug;

#[path="display.rs"]
mod display;

#[path="formatted_prints.rs"]
mod formatted_prints;

use doc_comments::doc::Person;

fn main() {
    loop {
        println!("Hello, world!, I am Prats");
        println!("I am Ready to learn Rust programming language!");

        println!(); // Give a blank line for cleaner spacing

        //create a interactive selection menu
        match show_select_validation::<Selection>("Select you want to run (move up & down or type a number):") {
            Ok(Selection::RegularComments) => {
                println!("Test Regular Comments");
                comments::regular_comments();

                // call after selection helper
                if !offer_after_selection() {
                    println!("See you next time!");
                    std::process::exit(0);
                };
            }
            Ok(Selection::DocumentationComments) => {
                println!("Test Doc Comments");
                let prats = Person::new("Prats");
                prats.hello();

                // call after selection helper
                if !offer_after_selection() {
                    println!("See you next time!");
                    std::process::exit(0);
                };
            }
            Ok(Selection::DebugFormattedPrints) => {
                debug::debug_print();

                // call after selection helper
                if !offer_after_selection() {
                    println!("See you next time!");
                    std::process::exit(0);
                };
            },
            Ok(Selection::DisplayFormattedPrints) => {
                display::display_print();

                // call after selection helper
                if !offer_after_selection() {
                    println!("See you next time!");
                    std::process::exit(0);
                };
            },
            Ok(Selection::FormattedPrints) => {
                formatted_prints::formatted_print();

                // call after selection helper
                if !offer_after_selection() {
                    println!("See you next time!");
                    std::process::exit(0);
                };
            },
            Ok(Selection::Back) => {
                break;
            }
            Ok(Selection::Exit) => {
                println!("See you next time!");
                std::process::exit(0);
            }
            Err(err) => {
                error_handler(err);
                std::process::exit(1);
            }
        }
    }
}

// public function to print hello world message
pub fn export_main(){
    main();
}