use std::fmt::Display;

trait Describe {
    fn describe(&self) -> String;
}

struct Labeled<T> {
    label: &'static str,
    value: T,
}

// TODO: Fix the compiler errors.
impl Describe for Labeled<T> {
    fn describe(&self) -> String {
        format!("{}: {}", self.label, self.value)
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
    fn describe() {
        let age = Labeled {
            label: "age",
            value: 30,
        };
        let name = Labeled {
            label: "name",
            value: "Ana",
        };
        assert_eq!(age.describe(), "age: 30");
        assert_eq!(name.describe(), "name: Ana");
    }
}
