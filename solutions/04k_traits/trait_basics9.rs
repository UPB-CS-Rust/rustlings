use std::ops::Add;

#[derive(Debug, PartialEq, Clone, Copy)]
struct Vec2 {
    x: f64,
    y: f64,
}

impl Add for Vec2 {
    type Output = Vec2;

    fn add(self, other: Vec2) -> Vec2 {
        Vec2 {
            x: self.x + other.x,
            y: self.y + other.y,
        }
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
    fn add_vectors() {
        let a = Vec2 { x: 1.0, y: 2.0 };
        let b = Vec2 { x: 0.5, y: -4.0 };
        assert_eq!(a + b, Vec2 { x: 1.5, y: -2.0 });
        assert_eq!(a + b + a, Vec2 { x: 2.5, y: 0.0 });
    }
}
