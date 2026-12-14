// Returns a reference to the largest element of a non-empty slice.
// TODO: Fix the compiler error by adding a trait bound.
fn largest<T>(items: &[T]) -> &T {
    let mut largest = &items[0];

    for item in items {
        if item > largest {
            largest = item;
        }
    }

    largest
}

fn main() {
    // You can optionally experiment here.
}

// Don't change the tests!
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers() {
        assert_eq!(*largest(&[3, 9, 2]), 9);
        assert_eq!(*largest(&[1.5, -2.0]), 1.5);
    }

    #[test]
    fn chars_and_texts() {
        assert_eq!(*largest(&['r', 'u', 's', 't']), 'u');
        assert_eq!(*largest(&["apple", "pear", "fig"]), "pear");
    }
}
