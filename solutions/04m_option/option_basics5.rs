// Returns the sum of the first and the last element.
// Returns `None` for an empty slice.
fn first_plus_last(numbers: &[i32]) -> Option<i32> {
    // `?` returns `None` from the function if there is no value.
    let first = numbers.first()?;
    let last = numbers.last()?;

    Some(first + last)
}

fn main() {
    // You can optionally experiment here.
}

// Don't change the tests!
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums() {
        assert_eq!(first_plus_last(&[1, 2, 3]), Some(4));
        assert_eq!(first_plus_last(&[5]), Some(10));
        assert_eq!(first_plus_last(&[]), None);
    }

    #[test]
    fn uses_question_mark() {
        // This test checks the source code of this exercise!
        let source = include_str!("option_basics5.rs");
        let function = source.split("fn main").next().unwrap();
        assert!(!function.contains("None =>"), "Use `?` instead of `match`");
    }
}
