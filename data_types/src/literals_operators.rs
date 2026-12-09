pub fn literals_and_operators(){
    // Integer addition
    println!("=========== Literals and Operators ===========");
    println!("===========Integer Addition=========== ");
    println!("1 + 2 = {}", 1u32 + 2);

    // Integer subtraction
    println!("===========Integer Subtraction=========== ");
    println!("1 - 2 = {}", 1i32 - 2);
    // TODO Try changing 'i32` to `u32` to see why the type is important in this case.
    //println!("1 - 2 = {}", 1u32 - 2); //error: attempt to compute `1_u32 - 2_u32`, which would overflow

    // Scientific notation
    println!("===========Scientific Notation=========== ");
    println!("1e4 is {}, -2.5e-3 is {}", 1e4, -2.5e-3);

    // Short-circuiting boolean logic
    println!("===========Short-circuiting Boolean Logic=========== ");
    println!("true AND false is {}", true && false);
    println!("true OR false is {}", true || false);
    println!("NOT true is {}", !true);

    // Bitwise operations
    println!("===========Bitwise Operations=========== ");
    println!("0011 AND 0101 is {:04b}", 0b0011u32 & 0b0101);
    println!("0011 OR 0101 is {:04b}", 0b0011u32 | 0b0101);
    println!("0011 XOR 0101 is {:04b}", 0b0011u32 ^ 0b0101);
    println!("1 << 5 is {}", 1u32 << 5);
    println!("0x80 >> 2 is 0x{:x}", 0x80u32 >> 2);

    // Use underscores to improve readability!
    println!("===========Underscores for Readability=========== ");
    println!("One million is written as {}", 1_000_000u32);
}