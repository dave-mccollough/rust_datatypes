fn main() {
    // Compiler won't compile - out of range for i8
    // let eight_bit: i8 = -112
    // Compiler won't compile - unsigned integers don't support negative values
    // let eight_bit_unsigned: u8 = -15

    //  The following will compile
    let sixteeen_bit_signed: i16 = -32500;
    let sixteen_bit_unsigned: i16 = 64000;

    let thirty_two_bit_signed = -2147483648;
    let thirty_two_bit_unsigned = 42949672956;

    // you can also add value type after the integer
    let new_value = 20i8;
}

