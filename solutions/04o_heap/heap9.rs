use std::collections::HashMap;

// Counts how often each word appears in the text.
fn word_count(text: &str) -> HashMap<String, u32> {
    let mut counts = HashMap::new();

    for word in text.split_whitespace() {
        *counts.entry(String::from(word)).or_insert(0) += 1;
    }

    counts
}

fn main() {
    // You can optionally experiment here.
}

// Don't change the tests!
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts() {
        let counts = word_count("the cat and the hat and the bat");
        assert_eq!(counts.get("the"), Some(&3));
        assert_eq!(counts.get("and"), Some(&2));
        assert_eq!(counts.get("cat"), Some(&1));
        assert_eq!(counts.get("dog"), None);
        assert_eq!(counts.len(), 5);
    }
}
