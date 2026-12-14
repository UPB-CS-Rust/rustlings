// TODO: The tests don't compile. Allow `x` and `y` to have different types.
struct Point<T> {
    x: T,
    y: T,
}

fn swap_xy<T>(p: Point<T>) -> Point<T> {
    Point { x: p.y, y: p.x }
}

fn main() {
    // You can optionally experiment here.
}

// Don't change the tests!
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_types() {
        let p = swap_xy(Point { x: 1, y: 2 });
        assert_eq!((p.x, p.y), (2, 1));
    }

    #[test]
    fn different_types() {
        let p = swap_xy(Point { x: 5, y: 2.5 });
        assert_eq!(p.x, 2.5);
        assert_eq!(p.y, 5);
    }
}
