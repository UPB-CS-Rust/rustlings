// Adds two optional numbers:
// - If both are present, returns their sum.
// - If only one is present, returns that one.
// - If none is present, returns `None`.
fn add(a: Option<i32>, b: Option<i32>) -> Option<i32> {
    // TODO: Implement this function.
    None
}

fn main() {
    // You can optionally experiment here.
}

// Don't change the tests!
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn combinations() {
        assert_eq!(add(Some(2), Some(3)), Some(5));
        assert_eq!(add(Some(2), None), Some(2));
        assert_eq!(add(None, Some(3)), Some(3));
        assert_eq!(add(None, None), None);
    }
}
