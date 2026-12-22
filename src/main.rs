fn main() {

    // Integers
    // Compiler won't compile - out of range for i8
    // let eight_bit: i8 = -112
    // Compiler won't compile - unsigned integers don't support negative values
    // let eight_bit_unsigned: u8 = -15

    //  The following will compile
    let sixteeen_bit_signed: i16 = -32500;
    let sixteen_bit_unsigned: i16 = 6400;

    let thirty_two_bit_signed = -2147483648;
    let thirty_two_bit_unsigned = 232322;

    // you can also add value type after the integer
    let new_value = 20i8;

    // Using underscore as visual seperator for numbers
    let new_integer_value = 32_500;

    // usize and isize
    // usize
    // type for counting items and indexing,
    let days: usize = 55;    
    // isize
    // Type for measuring distance between memory locations
    let years: isize = -15_000;
    // Both automatically adjust their byte size to match the pointer width of the CPU you compile for

    // Strings and Raw Strings

    // String literals
    // Strings whose values the compiler knows at compile time
    // You can inject special characters
    // Force a line break
    println!("Hello World, \n Welcome to Rust!");
    // Force a tab
    println!("\tHello World!");

    // Double quotes in a string
    println!("Jake said \"hello!\"");

    // Escape backslash
    let filepath = "C:\\My Documents\\Videos";
    println!("{filepath}");

    // Raw string 
    let video_filepath = r"C:\My Documents\Videos";
}

