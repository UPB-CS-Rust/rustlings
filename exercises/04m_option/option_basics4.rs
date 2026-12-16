// Returns the element at `index`, or 0 if the index is invalid.
fn get_or_zero(numbers: &[i32], index: usize) -> i32 {
    // TODO: This panics for invalid indices. Use `get` and `unwrap_or`.
    numbers[index]
}

// Returns `true` if the index is valid.
fn is_valid(numbers: &[i32], index: usize) -> bool {
    // TODO: Use `get` and `is_some`.
    false
}

fn main() {
    // You can optionally experiment here.
}

// Don't change the tests!
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values() {
        let numbers = [10, 20, 30];
        assert_eq!(get_or_zero(&numbers, 1), 20);
        assert_eq!(get_or_zero(&numbers, 3), 0);
    }

    #[test]
    fn validity() {
        let numbers = [10, 20, 30];
        assert!(is_valid(&numbers, 2));
        assert!(!is_valid(&numbers, 3));
    }
}
