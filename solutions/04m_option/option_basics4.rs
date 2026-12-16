// Returns the element at `index`, or 0 if the index is invalid.
fn get_or_zero(numbers: &[i32], index: usize) -> i32 {
    // `get` returns an `Option<&i32>`, `copied` turns it into `Option<i32>`.
    // `*numbers.get(index).unwrap_or(&0)` would work too.
    numbers.get(index).copied().unwrap_or(0)
}

// Returns `true` if the index is valid.
fn is_valid(numbers: &[i32], index: usize) -> bool {
    numbers.get(index).is_some()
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
