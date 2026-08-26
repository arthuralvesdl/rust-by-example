use std::fmt; // Import the `fmt` module.

// Define a structure named `List` containing a `Vec`.
struct List(Vec<i32>);

impl fmt::Display for List {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // Create a reference to the Vec<i32> stored in the List struct.
        let vec = &self.0;

        write!(f, "[")?;

        // Iterate over `v` in `vec` while enumerating the iteration
        // index in `index`.
        for (index, v) in vec.iter().enumerate() {
            // For every element except the first, add a comma.
            // Use the ? operator to return on errors.
            if index != 0 {
                write!(f, ", ")?;
            }
            write!(f, "{}: {}", index, v)?;
        }

        // Close the opened bracket and return a fmt::Result value.
        write!(f, "]")
    }
}
pub fn testcase_list() {
    let v = List(vec![1, 2, 3]);
    println!("{}", v);

    /*
    for (index, value) in vec.iter().enumerate() {

    Isso aparece o tempo inteiro em Rust.

    Pense:

    vec.iter()

    → "quero percorrer os elementos"

    vec.iter().enumerate()

    → "quero percorrer os elementos e saber a posição de cada um"

    E:

    for (index, value) in ...

    → "para cada (índice, valor) faça alguma coisa".
    */
}
