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

// Returns "<name> with area <area>".
// TODO: Fix the compiler error.
fn describe(shape: &Shape) -> String {
    format!("{} with area {}", shape.name(), shape.area())
}

fn main() {
    // You can optionally experiment here.
}

// Don't change the tests!
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn descriptions() {
        assert_eq!(describe(&Square(2.0)), "square with area 4");
        assert_eq!(describe(&Circle(1.0)), "circle with area 3");
    }
}
