use std::fmt::Display;

// Returns the value in angle brackets, for example "<42>".
fn label(value: impl Display) -> String {
    format!("<{value}>")
}

fn answer() -> impl Display {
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
