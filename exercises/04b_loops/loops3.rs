// Returns 1 + 2 + ... + n
fn sum_to(n: u32) -> u32 {
    (n * (n + 1)) / 2
}

// Returns 1 * 2 * ... * n (and 1 for n = 0)
fn factorial(n: u64) -> u64 {
    let mut product = 1;

    // TODO: Fix the range.
    for i in 1..(n + 1) {
        product *= i;
    }

    product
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
        assert_eq!(sum_to(0), 0);
        assert_eq!(sum_to(1), 1);
        assert_eq!(sum_to(5), 15);
        assert_eq!(sum_to(100), 5050);
    }

    #[test]
    fn factorials() {
        assert_eq!(factorial(0), 1);
        assert_eq!(factorial(1), 1);
        assert_eq!(factorial(5), 120);
        assert_eq!(factorial(20), 2_432_902_008_176_640_000);
    }
}
