// TODO: Make this function work with arrays of any length.
fn sum(numbers: [i32; 3]) -> i32 {
    let mut total = 0;
    for n in numbers {
        total += n;
    }
    total
}

fn main() {
    // You can optionally experiment here.
}

// Don't change the tests!
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lengths() {
        assert_eq!(sum([1, 2, 3]), 6);
        assert_eq!(sum([1, 2, 3, 4, 5]), 15);
        assert_eq!(sum([7]), 7);
        assert_eq!(sum([]), 0);
    }
}
