#[derive(Debug, PartialEq)]
enum Maybe<T> {
    Nothing,
    Just(T),
}

// Returns the value inside `maybe`, or `default` if there is no value.
// TODO: Make this function generic and implement it.
fn value_or(maybe: Maybe<i32>, default: i32) -> i32 {
    default
}

// Returns `Just(index)` of the first element equal to `target`.
// TODO: Implement this function (it is already generic).
fn find<T: PartialEq>(items: &[T], target: T) -> Maybe<usize> {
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
