trait Shape {
    fn area(&self) -> f64;
    fn name(&self) -> String;
}

struct Square(f64);
struct Circle(f64);

impl Shape for Square {
    fn area(&self) -> f64 {
        self.0 * self.0
    }

    fn name(&self) -> String {
        String::from("square")
    }
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        3.0 * self.0 * self.0 // Our circles use π = 3.
    }

    fn name(&self) -> String {
        String::from("circle")
    }
}

// Static dispatch: a separate copy of this function exists for each `T`.
// TODO: Make this function accept trait objects too (see the test).
fn double_area<T: Shape>(shape: &T) -> f64 {
    2.0 * shape.area()
}

fn main() {
    // You can optionally experiment here.
}

// Don't change the tests!
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn concrete_types() {
        assert_eq!(double_area(&Square(3.0)), 18.0);
        assert_eq!(double_area(&Circle(1.0)), 6.0);
    }

    #[test]
    fn trait_objects() {
        let shapes: Vec<Box<dyn Shape>> = vec![Box::new(Square(1.0)), Box::new(Circle(1.0))];
        // `shape` is a `&Box<dyn Shape>`, `&**shape` is a `&dyn Shape`.
        let shape: &dyn Shape = &*shapes[0];
        assert_eq!(double_area(shape), 2.0);
        assert_eq!(double_area(&*shapes[1]), 6.0);
    }
}
