// call inquire lib to help create interactive selection on terminals with error handler
use inquire::{InquireError, Select};
// call strum, fmt lib for help displaying and formatting the enum
use strum::{Display, EnumIter, IntoEnumIterator};
use std::fmt;

// create enum for selection menu
#[derive(Debug, Clone, Copy, Display, EnumIter)]
enum Selection {
    #[strum(serialize = "Scalar Types")]
    ScalarTypes,

    #[strum(serialize = "Compound Types")]
    CompoundTypes,

    #[strum(serialize = "Literals and Operators")]
    LiteralsAndOperators,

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

#[path="scalar_types.rs"]
mod scalar_types_module;

#[path="compound_types.rs"]
mod compound_types_module;

#[path="literals_operators.rs"]
mod literals_operators_module;

fn main() {
    loop {
        println!(); // Give a blank line for cleaner spacing

        //create a interactive selection menu
        match show_select_validation::<Selection>("Select you want to run (move up & down or type a number):") {
            Ok(Selection::ScalarTypes) => {
                println!("Running Scalar Types...");
                println!("==== Data Types: Scalar Types ====");
                let ints = scalar_types_module::IntegerType::default();
                let floats = scalar_types_module::FloatingPointType::default();
                let nums = scalar_types_module::NumberType::default();
                let boolean = scalar_types_module::BooleanType::default();
                let character = scalar_types_module::CharacterType::default();

                println!("{}\n", ints);
                println!("{}\n", floats);
                println!("{}\n", nums);
                println!("{}\n", boolean);
                println!("{}\n", character);
                scalar_types_module::scalar_types();

                // call after selection helper
                if !offer_after_selection() {
                    println!("See you next time!");
                    std::process::exit(0);
                };
            }
            Ok(Selection::CompoundTypes) => {
                println!("Running Compound Types...");
                println!("==== Data Types: Compound Types ====");
                let tuple = compound_types_module::TupleType::default();
                let array=compound_types_module::ArrayType::default();
                
                println!("{}\n", tuple);
                println!("{}\n", array);
                compound_types_module::compound_types();

                // call after selection helper
                if !offer_after_selection() {
                    println!("See you next time!");
                    std::process::exit(0);
                };
            }
            Ok(Selection::LiteralsAndOperators) => {
                println!("Running Literals and Operators...");
                println!("==== Data Types: Literals and Operators ====");
                literals_operators_module::literals_and_operators();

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

pub fn export_main(){
    main();
}
