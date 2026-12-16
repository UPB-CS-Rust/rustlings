struct Point<T, U> {
    x: T,
    y: U,
}

// The types switch places too.
fn swap_xy<T, U>(p: Point<T, U>) -> Point<U, T> {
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
