trait Shape {
    fn area(&self) -> f64;

    // Returns a copy of the shape with all sides doubled.
    // Excluded from trait objects, so `dyn Shape` is allowed.
    fn doubled(&self) -> Self
    where
        Self: Sized;
}

struct Square(f64);

impl Shape for Square {
    fn area(&self) -> f64 {
        self.0 * self.0
    }

    fn doubled(&self) -> Self {
        Square(self.0 * 2.0)
    }
}

fn largest_area(shapes: &[Box<dyn Shape>]) -> f64 {
    let mut largest = 0.0;
    for shape in shapes {
        if shape.area() > largest {
            largest = shape.area();
        }
    }
    largest
}

fn main() {
    // You can optionally experiment here.
}

// Don't change the tests!
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn concrete() {
        assert_eq!(Square(1.5).doubled().area(), 9.0);
    }

    #[test]
    fn objects() {
        let shapes: Vec<Box<dyn Shape>> = vec![Box::new(Square(1.0)), Box::new(Square(3.0))];
        assert_eq!(largest_area(&shapes), 9.0);
    }
}
