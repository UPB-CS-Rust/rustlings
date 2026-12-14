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

// Returns the sum of the areas of all shapes.
fn total_area(shapes: &[Box<dyn Shape>]) -> f64 {
    // TODO: Implement this function.
    0.0
}

fn main() {
    // You can optionally experiment here.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixed_shapes() {
        // TODO: Create a vector with a `Square(2.0)`, a `Circle(1.0)` and a
        // `Square(1.0)` so that the test passes.
        let shapes: Vec<Box<dyn Shape>> = vec![];

        assert_eq!(shapes.len(), 3);
        assert_eq!(total_area(&shapes), 8.0);
        assert_eq!(shapes[1].name(), "circle");
    }
}
