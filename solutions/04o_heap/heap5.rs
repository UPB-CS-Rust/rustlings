// Returns the sum of the numbers.
fn sum(numbers: &[i32]) -> i32 {
    let mut total = 0;
    for n in numbers {
        total += n;
    }
    total
}

// Adds `amount` to every number.
fn add_to_all(numbers: &mut [i32], amount: i32) {
    for n in numbers {
        *n += amount;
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
    fn sums() {
        let v = vec![1, 2, 3];
        assert_eq!(sum(&v), 6);
        assert_eq!(sum(&[10, 20]), 30);
        assert_eq!(v.len(), 3);
    }

    #[test]
    fn adding() {
        let mut v = vec![1, 2, 3];
        add_to_all(&mut v, 10);
        assert_eq!(v, vec![11, 12, 13]);
    }
}
