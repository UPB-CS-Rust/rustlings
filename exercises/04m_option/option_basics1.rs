// Divides `a` by `b`. Returns `None` if `b` is 0.
// TODO: Fix the return type and implement the function.
fn divide(a: i32, b: i32) -> i32 {
    a / b
}

fn main() {
    // You can optionally experiment here.
}

// Don't change the tests!
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn possible() {
        assert_eq!(divide(10, 2), Some(5));
        assert_eq!(divide(-9, 3), Some(-3));
    }

    #[test]
    fn by_zero() {
        assert_eq!(divide(1, 0), None);
    }
}
