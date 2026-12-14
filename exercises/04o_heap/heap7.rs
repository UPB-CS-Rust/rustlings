// Returns the initials of a full name, for example "J.R.R.T." for
// "John Ronald Reuel Tolkien".
fn initials(full_name: &str) -> String {
    // TODO: Implement this function.
    String::new()
}

fn main() {
    // You can optionally experiment here.
}

// Don't change the tests!
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert_eq!(initials("John Ronald Reuel Tolkien"), "J.R.R.T.");
        assert_eq!(initials("Ada Lovelace"), "A.L.");
        assert_eq!(initials("  Grace   Hopper "), "G.H.");
        assert_eq!(initials(""), "");
    }
}
