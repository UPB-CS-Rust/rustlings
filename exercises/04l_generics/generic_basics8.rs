trait Shape {
    fn area(&self) -> f64;
}

struct Square(f64);
struct Circle(f64);

impl Shape for Square {
    fn area(&self) -> f64 {
        self.0 * self.0
    }
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        3.0 * self.0 * self.0 // Our circles use π = 3.
    }
}

// TODO: Implement the following functions.

// Returns the sum of the areas of all shapes.
fn total_area<T: Shape>(shapes: &[T]) -> f64 {
    0.0
}

// Returns `true` if `a` has a bigger area than `b`.
fn bigger<A: Shape, B: Shape>(a: &A, b: &B) -> bool {
    false
}

fn main() {
    // You can optionally experiment here.
}

// Don't change the tests!
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn totals() {
        assert_eq!(total_area(&[Square(1.0), Square(2.0)]), 5.0);
        assert_eq!(total_area(&[Circle(1.0), Circle(2.0)]), 15.0);
    }

    #[test]
    fn comparison() {
        assert!(bigger(&Circle(1.0), &Square(1.0)));
        assert!(!bigger(&Square(1.0), &Circle(1.0)));
        assert!(bigger(&Square(3.0), &Circle(1.0)));
    }
}
