use std::num::ParseIntError;

// Parses the text as a number and doubles it.
// TODO: Fix the compiler error by using the `?` operator.
fn parse_and_double(text: &str) -> Result<i32, ParseIntError> {
    let number = text.parse::<i32>();
    Ok(number * 2)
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
        assert_eq!(parse_and_double("21"), Ok(42));
        assert_eq!(parse_and_double("-5"), Ok(-10));
    }

    #[test]
    fn not_numbers() {
        assert!(parse_and_double("abc").is_err());
        assert!(parse_and_double("").is_err());
    }
}
