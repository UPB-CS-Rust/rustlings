trait Shape {
    fn area(&self) -> f64;
    fn perimeter(&self) -> f64;
}

struct Rectangle {
    width: f64,
    height: f64,
}

// TODO: Fix the compiler errors.
impl Shape for Rectangle {
    fn area(&self) -> f64 {
        width * height
    }

    fn perimeter(&self) -> f64 {
        2.0 * (width + height)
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
    fn rectangle() {
        let r = Rectangle {
            width: 3.0,
            height: 4.0,
        };
        assert_eq!(r.area(), 12.0);
        assert_eq!(r.perimeter(), 14.0);
    }
}
