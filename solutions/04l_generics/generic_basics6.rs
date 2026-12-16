#[derive(Debug, PartialEq)]
enum Maybe<T> {
    Nothing,
    Just(T),
}

// Returns the value inside `maybe`, or `default` if there is no value.
fn value_or<T>(maybe: Maybe<T>, default: T) -> T {
    match maybe {
        Maybe::Just(value) => value,
        Maybe::Nothing => default,
    }
}

// Returns `Just(index)` of the first element equal to `target`.
fn find<T: PartialEq>(items: &[T], target: T) -> Maybe<usize> {
    for (i, item) in items.iter().enumerate() {
        if *item == target {
            return Maybe::Just(i);
        }
    }

    Maybe::Nothing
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
        assert_eq!(value_or(Maybe::Just(5), 0), 5);
        assert_eq!(value_or(Maybe::Nothing, 0), 0);
        assert_eq!(value_or(Maybe::Just("yes"), "no"), "yes");
    }

    #[test]
    fn finding() {
        assert_eq!(find(&[1, 2, 3], 3), Maybe::Just(2));
        assert_eq!(find(&['a', 'b'], 'z'), Maybe::Nothing);
    }
}
