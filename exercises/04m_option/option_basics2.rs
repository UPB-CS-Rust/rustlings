// Returns a description of the age:
// - "unknown" if there is no age,
// - "minor" for ages below 18,
// - "adult" otherwise.
fn describe(age: Option<u32>) -> &'static str {
    // TODO: Fix the compiler error by handling both cases with `match`.
    if age < 18 { "minor" } else { "adult" }
}

fn main() {
    // You can optionally experiment here.
}

// Don't change the tests!
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ages() {
        assert_eq!(describe(Some(12)), "minor");
        assert_eq!(describe(Some(18)), "adult");
        assert_eq!(describe(None), "unknown");
    }
}
