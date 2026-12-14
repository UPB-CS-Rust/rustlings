use std::num::ParseIntError;

// Parses all texts as numbers and returns their sum. Fails with the error of
// the first text that isn't a number.
fn sum_all(texts: &[&str]) -> Result<i64, ParseIntError> {
    let mut sum = 0;

    for text in texts {
        sum += text.parse::<i64>()?;
    }

    Ok(sum)
}

fn main() {
    // You can optionally experiment here.
}

// Don't change the tests!
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_numbers() {
        assert_eq!(sum_all(&["1", "2", "39"]), Ok(42));
        assert_eq!(sum_all(&[]), Ok(0));
    }

    #[test]
    fn some_not_numbers() {
        assert!(sum_all(&["1", "two", "3"]).is_err());
    }
}
