// TODO: Make this function generic so that it works for any type.
fn swap(pair: (i32, i32)) -> (i32, i32) {
    (pair.1, pair.0)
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
        assert_eq!(swap((1, 2)), (2, 1));
    }

    #[test]
    fn texts() {
        assert_eq!(swap(("a", "b")), ("b", "a"));
        let (x, y) = swap((String::from("left"), String::from("right")));
        assert_eq!(x, "right");
        assert_eq!(y, "left");
    }
}
