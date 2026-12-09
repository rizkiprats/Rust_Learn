// This structure cannot be printed either with `fmt::Display` or
// with `fmt::Debug`.
pub struct UnPrintable(pub i32);

// The `derive` attribute automatically creates the implementation
// required to make this `struct` printable with `fmt::Debug`.
#[derive(Debug)]
pub struct DebugPrintable(pub i32);

// Derive the `fmt::Debug` implementation for `Structure`. `Structure`
// is a structure which contains a single `i32`.
#[derive(Debug)]
pub struct Structure(pub i32);

// Put a `Structure` inside of the structure `Deep`. Make it printable
// also.
#[derive(Debug)]
pub struct Deep(pub Structure);

#[derive(Debug)]
pub struct Person<'a> {
    pub name: &'a str,
    pub age: u8
}

fn main(){
    /*Debug Test*/
    let un_printable = UnPrintable(3);
    let reference = &un_printable;
    println!("Now will print the Unprintable struct value = {:?}", 3*reference.0);

    let printable = DebugPrintable(7);
    println!("Now will print the DebugPrintable struct value = {:?}", printable.0);

    // Printing with `{:?}` is similar to with `{}`.
    println!("Months in a year = {:?}", 12);
    println!("{1:?} {0:?} is the {actor:?} name.",
             "Slater", "Christian", actor="actor's");

    // `Structure` is printable!
    let structure = Structure(3);
    println!("Now will print the Structure struct value = {:?}", structure.0);

    // The problem with `derive` is there is no control over how
    // the results look. What if I want this to just show a `7`?
    let deep = Deep(Structure(7));
    println!("Now will print the Deep struct value = {:?}", deep.0.0);

    let name = "Pratss";
    let age = 26;
    let pratss = Person { name, age };

    // Pretty print
    println!("{:#?}", pratss);
    println!("NAME:{:?}, AGE:{:?}", pratss.name, pratss.age);
    /* Debug Test*/
}

pub fn debug_print() {
    main()
}