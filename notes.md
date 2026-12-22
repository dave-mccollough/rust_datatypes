# Rust Datatypes

- Every Rust value has a datatype
- Rust is statically typed
  - Compiler must know the types of all variables at compile time
- The compiler can infer types of variables based on their initial assignments

## Scaler Types

- A type that holds a single value
- Rust has 4 scaler types
  - integers
  - floating point numbers
  - booleans
  - characters
- Integers are a whole number
- Floating point numbers are decimals

## Signed and Unsigned Integers

- Signed Integers
  - Support positive and negative values
  - Start with an `i`
- Unsigned Integers
  - Only support `0` and positive values
  - Can store larger positive max values
  - Start with a `u`

## Bits

- the number after the `i` or `u` refers to the amount of bits the integer needs in your computers memory
- Bit is the smallest unit of computer memory
  - Represents the value of 1 or 0
    - 1024 bytes in a KB
    - 1024 KB in a MB
    - 1024 MB in a GB
- i32 requires 32 bits (4 bytes) of memory
- f64 requires 64 bits (8 bytes) of memory
