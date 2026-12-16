// Returns the number of characters (not bytes!) in the text.
fn char_count(text: &str) -> usize {
    // TODO: Fix this function.
    text.len()
}

// Returns the text with `!` appended, as a new `String`.
fn exclaim(text: &str) -> String {
    // TODO: Create a `String` from `text` and append "!".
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
    fn counting() {
        assert_eq!(char_count("rust"), 4);
        assert_eq!(char_count("mână"), 4);
        assert_eq!("mână".len(), 6);
        assert_eq!(char_count("🦀🦀"), 2);
    }

    #[test]
    fn exclaiming() {
        assert_eq!(exclaim("Salut"), "Salut!");
        assert_eq!(exclaim(""), "!");
    }
}
