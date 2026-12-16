// Returns a vector with all even numbers from 0 up to and including `limit`.
fn evens(limit: u32) -> Vec<u32> {
    let mut result = Vec::new();

    for n in (0..=limit).step_by(2) {
        result.push(n);
    }

    result
}

fn main() {
    // You can optionally experiment here.
}

// Don't change the tests!
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small() {
        assert_eq!(evens(0), vec![0]);
        assert_eq!(evens(7), vec![0, 2, 4, 6]);
    }

    #[test]
    fn length() {
        let v = evens(100);
        assert_eq!(v.len(), 51);
        assert_eq!(v[50], 100);
    }
}
