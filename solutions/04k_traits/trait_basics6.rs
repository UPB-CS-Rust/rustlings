trait Polygon {
    const SIDES: u32;

    // Creates a polygon with all sides of length 1.
    fn unit() -> Self;

    fn side(&self) -> f64;

    fn perimeter(&self) -> f64 {
        Self::SIDES as f64 * self.side()
    }
}

struct Square {
    side: f64,
}

struct Triangle {
    side: f64,
}

impl Polygon for Square {
    const SIDES: u32 = 4;

    fn unit() -> Self {
        Square { side: 1.0 }
    }

    fn side(&self) -> f64 {
        self.side
    }
}

impl Polygon for Triangle {
    const SIDES: u32 = 3;

    fn unit() -> Self {
        Triangle { side: 1.0 }
    }

    fn side(&self) -> f64 {
        self.side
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
    fn constants() {
        assert_eq!(Square::SIDES, 4);
        assert_eq!(Triangle::SIDES, 3);
    }

    #[test]
    fn units() {
        assert_eq!(Square::unit().perimeter(), 4.0);
        assert_eq!(Triangle::unit().perimeter(), 3.0);
        assert_eq!(Triangle { side: 2.5 }.perimeter(), 7.5);
    }
}
