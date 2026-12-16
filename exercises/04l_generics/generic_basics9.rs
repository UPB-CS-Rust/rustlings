use std::fmt::Display;

// Returns the value in angle brackets, for example "<42>".
// TODO: Fix the compiler error by giving `value` a type using `impl`.
fn label(value) -> String {
    format!("<{value}>")
}

// TODO: Fix the compiler error by using `impl` in the return type.
fn answer() -> Display {
    42
}

fn main() {
    // You can optionally experiment here.
}

// Don't change the tests!
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels() {
        assert_eq!(label(42), "<42>");
        assert_eq!(label("rust"), "<rust>");
        assert_eq!(label(answer()), "<42>");
    }
}
