#![allow(unused)]

use core::fmt;
pub fn display() {
    // Import (via `use`) the `fmt` module to make it available.
    use std::fmt;

    // Define a structure for which `fmt::Display` will be implemented. This is
    // a tuple struct named `Structure` that contains an `i32`.
    struct Structure(i32);

    // To use the `{}` marker, the trait `fmt::Display` must be implemented
    // manually for the type.
    impl fmt::Display for Structure {
        // This trait requires `fmt` with this exact signature.
        fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
            // Write strictly the first element into the supplied output
            // stream: `f`. Returns `fmt::Result` which indicates whether the
            // operation succeeded or failed. Note that `write!` uses syntax which
            // is very similar to `println!`.
            write!(f, "{}", self.0)
        }
    }

    let structure = Structure(2);

    println!("{:#}", structure)
}

pub fn exercise() {
    #[derive(Debug)]
    struct Complex {
        real: f32,
        imag: f32,
    }

    impl fmt::Display for Complex {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            let sign = if self.imag >= 0.0 { '+' } else { '-' };
            write!(f, "{} {} {}i", self.real, sign, self.imag.abs())
        }
    }

    let complex = Complex {
        real: 3.3,
        imag: 7.2,
    };

    println!("Debug: {}", complex);
    println!("Display: {:?}", complex)
}
