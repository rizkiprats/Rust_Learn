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