struct Contact {
    name: String,
    phone: Option<String>,
}

// Returns "<name>: <phone>" or "<name>: no phone".
fn summary(contact: &Contact) -> String {
    // Matching on a reference doesn't move the `String` out of the struct.
    match &contact.phone {
        Some(phone) => format!("{}: {}", contact.name, phone),
        None => format!("{}: no phone", contact.name),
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
    fn with_phone() {
        let c = Contact {
            name: String::from("Ana"),
            phone: Some(String::from("0722 000 000")),
        };
        assert_eq!(summary(&c), "Ana: 0722 000 000");
    }

    #[test]
    fn without_phone() {
        let c = Contact {
            name: String::from("Dan"),
            phone: None,
        };
        assert_eq!(summary(&c), "Dan: no phone");
    }
}
