use std::fmt;

struct Point {
    x: i32,
    y: i32,
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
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
    fn display() {
        let p = Point { x: 3, y: -4 };
        assert_eq!(format!("{p}"), "(3, -4)");
        assert_eq!(format!("Point {}", Point { x: 0, y: 0 }), "Point (0, 0)");
    }
}
