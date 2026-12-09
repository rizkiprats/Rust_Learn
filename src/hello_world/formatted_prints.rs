#[path="debug.rs"]
mod debug;

#[path="display.rs"]
mod display;

#[path="formatting.rs"]
mod formatting;

fn main() {
    /*Print Test*/
    // In general, the `{}` will be automatically replaced with any
    // arguments. These will be stringified.
    println!("{} days", 31);

    // Positional arguments can be used. Specifying an integer inside `{}`
    // determines which additional argument will be replaced. Arguments start
    // at 0 immediately after the format string.
    println!("{0}, this is {1}. {1}, this is {0}", "Alice", "Bob");

    // Different formatting can be invoked by specifying the format character
    // after a `:`.
    println!("Base 10:               {}",   69420); // 69420
    println!("Base 2 (binary):       {:b}", 69420); // 10000111100101100
    println!("Base 8 (octal):        {:o}", 69420); // 207454
    println!("Base 16 (hexadecimal): {:x}", 69420); // 10f2c

    // You can right-justify text with a specified width. This will
    // output "    1". (Four white spaces and a "1", for a total width of 5.)
    println!("Number = {number}, Number:>5 = {number:>5}", number=1);

    // You can pad numbers with extra zeroes,
    println!("Number = {number}, Number0:>5 = {number:0>5}", number=1); // 00001
    // and left-adjust by flipping the sign. This will output "10000".
    println!("Number = {number}, Number0<5 = {number:0<5}", number=1); // 10000

    // You can use named arguments in the format specifier by appending a `$`.
    println!("Number = {number}, Width = {width}, Number0:>Width = {number:0>width$}", number=1, width=5);

    // Rust even checks to make sure the correct number of arguments are used.
    // println!("My name is {0}, {1} {0}", "Bond");
    // FIXME ^ Add the missing argument: "James"
    println!("My name is {0}, {1} {0}", "Bond", "James");

    // Only types that implement fmt::Display can be formatted with `{}`. User-
    // defined types do not implement fmt::Display by default.

    #[allow(dead_code)] // disable `dead_code` which warn against unused module
    struct Structure(i32);

    // This will not compile because `Structure` does not implement
    // fmt::Display.
    // println!("This struct `{}` won't print...", Structure(3));
    // TODO ^ Try uncommenting this line

    // For Rust 1.58 and above, you can directly capture the argument from a
    // surrounding variable. Just like the above, this will output
    // "    1", 4 white spaces and a "1".
    let number: f64 = 1.0;
    let width: usize = 5;
    println!("Number = {number}, Width = {width}, Number:>Width = {number:>width$}");
    /*Print Test*/


    /*Debug Test*/
    let un_printable = debug::UnPrintable(3);
    let reference = &un_printable;
    println!("Now will print the Unprintable struct value = {:?}", 3*reference.0);

    let printable = debug::DebugPrintable(7);
    println!("Now will print the DebugPrintable struct value = {:?}", printable.0);

    // Printing with `{:?}` is similar to with `{}`.
    println!("Months in a year = {:?}", 12);
    println!("{1:?} {0:?} is the {actor:?} name.",
             "Slater", "Christian", actor="actor's");

    // `Structure` is printable!
    let structure = debug::Structure(3);
    println!("Now will print the Structure struct value = {:?}", structure.0);

    // The problem with `derive` is there is no control over how
    // the results look. What if I want this to just show a `7`?
    let deep =debug::Deep(debug::Structure(7));
    println!("Now will print the Deep struct value = {:?}", deep.0.0);

    let name = "Pratss";
    let age = 26;
    let pratss = debug::Person { name, age };

    // Pretty print
    println!("{:#?}", pratss);
    println!("NAME:{:?}, AGE:{:?}", pratss.name, pratss.age);
    /* Debug Test*/

    /*Display Test*/
    let minmax = display::MinMax(0, 14);

    println!("Compare structures:");
    println!("Display: {}", minmax);
    println!("Debug: {:?}", minmax);

    let big_range =   display::MinMax(-300, 300);
    let small_range = display::MinMax(-3, 3);

    println!("The big range is {big} and the small is {small}",
             small = small_range,
             big = big_range);

    let point = display::Point2D { x: 3.3, y: 7.2 };

    println!("Compare points:");
    println!("Display: {}", point);
    println!("Debug: {:?}", point);

    // The following line would not compile: both `Debug` and `Display`
    // were implemented, but `{:b}` requires `fmt::Binary` to be
    // implemented, which it hasn't been for `Point2D`.
    // println!("What does Point2D look like in binary: {:b}?", point);

    let v = display::List(vec![1, 2, 3]);
    println!("{}", v);
    /*Display Test*/

    /*Formatting Test*/
    for structure in [
        display::Structure(3),
        display::Structure(7),
        display::Structure(13),
    ] {
        println!("{:?}", structure);
    }
    for city in [
        formatting::City { name: "Dublin", lat: 53.347778, lon: -6.259722 },
        formatting::City { name: "Oslo", lat: 59.95, lon: 10.75 },
        formatting::City { name: "Vancouver", lat: 49.25, lon: -123.1 },
    ] {
        println!("{}", city);
    }
    for color in [
        formatting::Color { red: 128, green: 255, blue: 90 },
        formatting::Color { red: 0, green: 3, blue: 254 },
        formatting::Color { red: 0, green: 0, blue: 0 },
    ] {
        // Switch this to use {} once you've added an implementation
        // for fmt::Display.
        println!("{:?}", color);
    }
    /*Formatting Test*/
}

pub fn formatted_print() {
    main()
}