// Returns the nickname if there is one, otherwise the name.
fn display_name<'a>(name: &'a str, nickname: Option<&'a str>) -> &'a str {
    if let Some(nickname) = nickname {
        nickname
    } else {
        name
    }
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
        assert_eq!(display_name("Alexandru", Some("Alex")), "Alex");
        assert_eq!(display_name("Ana", None), "Ana");
    }
}
