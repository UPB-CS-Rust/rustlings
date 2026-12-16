use std::fmt;

struct Point {
    x: i32,
    y: i32,
}

// TODO: Implement `fmt::Display` for `Point` so that it is printed as `(x, y)`.

fn main() {
    // You can optionally experiment here.
}

// Don't change the tests!
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display() {
        let p = Point { x: 3, y: -4 };
        assert_eq!(format!("{p}"), "(3, -4)");
        assert_eq!(format!("Point {}", Point { x: 0, y: 0 }), "Point (0, 0)");
    }
}
