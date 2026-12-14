// Returns the initials of a full name, for example "J.R.R.T." for
// "John Ronald Reuel Tolkien".
fn initials(full_name: &str) -> String {
    let mut result = String::new();

    for word in full_name.split_whitespace() {
        if let Some(first) = word.chars().next() {
            result.push(first);
            result.push('.');
        }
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
    fn names() {
        assert_eq!(initials("John Ronald Reuel Tolkien"), "J.R.R.T.");
        assert_eq!(initials("Ada Lovelace"), "A.L.");
        assert_eq!(initials("  Grace   Hopper "), "G.H.");
        assert_eq!(initials(""), "");
    }
}
