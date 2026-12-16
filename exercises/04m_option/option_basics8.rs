// Returns the position of the first occurrence of `target`.
// TODO: Fix the return type and implement the function.
fn position(words: &[&str], target: &str) -> usize {
    0
}

fn main() {
    // You can optionally experiment here.
}

// Don't change the tests!
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn found() {
        assert_eq!(position(&["a", "b", "c", "b"], "b"), Some(1));
    }

    #[test]
    fn not_found() {
        assert_eq!(position(&["a", "b"], "z"), None);
        assert_eq!(position(&[], "a"), None);
    }
}
