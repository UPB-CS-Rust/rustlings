trait Double {
    fn double(&self) -> Self;
}

impl Double for i32 {
    fn double(&self) -> Self {
        *self * 2
    }
}

impl Double for String {
    fn double(&self) -> Self {
        format!("{self}{self}")
    }
}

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
