use std::ops::Add;

// TODO: Make `Pair` generic so that it can hold two values of any type.
struct Pair {
    first: i32,
    second: i32,
}

// TODO: Make this function generic. You will need a trait bound.
fn sum(pair: Pair) -> i32 {
    pair.first + pair.second
}

fn main() {
    // You can optionally experiment here.
}

// Don't change the tests!
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn integers() {
        assert_eq!(sum(Pair { first: 2, second: 3 }), 5);
    }

    #[test]
    fn floats() {
        assert_eq!(
            sum(Pair {
                first: 0.5,
                second: 0.25,
            }),
            0.75,
        );
    }

    #[test]
    fn texts() {
        let p = Pair {
            first: "rust",
            second: "acean",
        };
        assert_eq!(p.first, "rust");
        assert_eq!(p.second, "acean");
    }
}
