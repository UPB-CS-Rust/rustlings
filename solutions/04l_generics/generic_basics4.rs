use std::ops::Add;

struct Pair<T> {
    first: T,
    second: T,
}

fn sum<T: Add<Output = T>>(pair: Pair<T>) -> T {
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
        assert_eq!(
            sum(Pair {
                first: 2,
                second: 3
            }),
            5
        );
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
