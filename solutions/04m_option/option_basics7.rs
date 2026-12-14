// A parking spot that can hold one car (its plate number).
struct Spot {
    car: Option<String>,
}

// Removes the car from the spot and returns it (or `None` if it was empty).
fn leave(spot: &mut Spot) -> Option<String> {
    spot.car.take()
}

// Parks a car. Returns `false` (and changes nothing) if the spot is taken.
fn park(spot: &mut Spot, plate: &str) -> bool {
    if spot.car.is_some() {
        return false;
    }

    spot.car = Some(String::from(plate));
    true
}

fn main() {
    // You can optionally experiment here.
}

// Don't change the tests!
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parking() {
        let mut spot = Spot { car: None };
        assert_eq!(leave(&mut spot), None);

        assert!(park(&mut spot, "B-123-ABC"));
        assert!(!park(&mut spot, "CJ-01-XYZ"));

        assert_eq!(leave(&mut spot), Some(String::from("B-123-ABC")));
        assert!(spot.car.is_none());
        assert!(park(&mut spot, "CJ-01-XYZ"));
    }
}
