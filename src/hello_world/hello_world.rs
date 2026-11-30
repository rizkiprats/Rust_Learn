#[path="comments.rs"]
mod comments;

use doc_comments::doc::Person;

// public function to print hello world message
pub fn hello_world(){
    println!("Hello, world!, I am Prats");
    println!("I am Ready to learn Rust programming language!");
    
    print!("\n");
    println!("Test Regular Comments");
    comments::regular_comments();


    print!("\n");
    println!("Test Doc Comments");
    let prats = Person::new("Prats");
    prats.hello();
}