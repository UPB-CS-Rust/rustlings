trait Double {
    fn double(&self) -> Self;
}

// TODO: Implement `Double` for `i32` and for `String`.

fn main() {
    // You can optionally experiment here.
}

// Don't change the tests!
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers() {
        assert_eq!(21.double(), 42);
        assert_eq!((-3).double(), -6);
    }

    #[test]
    fn strings() {
        let s = String::from("ab");
        assert_eq!(s.double(), "abab");
        assert_eq!(s.double().double(), "abababab");
    }
}
