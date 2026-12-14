// Returns the sum of the numbers.
// TODO: Fix the parameter type so that it accepts both vectors and arrays.
fn sum(numbers: Vec<i32>) -> i32 {
    let mut total = 0;
    for n in numbers {
        total += n;
    }
    total
}

// Adds `amount` to every number.
fn add_to_all(numbers: &mut [i32], amount: i32) {
    // TODO: Loop over the vector mutably and change each element.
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
