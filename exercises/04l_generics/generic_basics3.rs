use std::fmt::Display;

// Returns the value printed twice and a copy of the value.
// TODO: Fix the compiler errors by adding the missing trait bounds
// in a `where` clause.
fn twice<T>(value: &T) -> (String, T) {
    (format!("{value} {value}"), value.clone())
}

fn main() {
    // You can optionally experiment here.
}

// Don't change the tests!
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn number() {
        assert_eq!(twice(&7), (String::from("7 7"), 7));
    }

    #[test]
    fn text() {
        let s = String::from("hi");
        let (printed, copy) = twice(&s);
        assert_eq!(printed, "hi hi");
        assert_eq!(copy, s);
    }
}
