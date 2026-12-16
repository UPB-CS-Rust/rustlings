const NAMES: [&str; 3] = ["Ana", "Bogdan", "Carmen"];

// Returns the name at `index`. An invalid index is a bug in the program,
// so the function should panic with the message "invalid name index".
fn name_at(index: usize) -> &'static str {
    // TODO: Use `get` and `expect`.
    NAMES[0]
}

fn main() {
    // You can optionally experiment here.
}

// Don't change the tests!
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid() {
        assert_eq!(name_at(1), "Bogdan");
        assert_eq!(name_at(2), "Carmen");
    }

    #[test]
    #[should_panic(expected = "invalid name index")]
    fn invalid() {
        name_at(3);
    }
}
