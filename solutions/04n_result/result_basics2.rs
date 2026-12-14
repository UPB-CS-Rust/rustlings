fn check_age(age: i32) -> Result<i32, String> {
    if age < 1 {
        Err(String::from("age must be positive"))
    } else {
        Ok(age)
    }
}

// Returns "Welcome, <age> year old!" or "Error: <message>".
fn welcome(age: i32) -> String {
    match check_age(age) {
        Ok(age) => format!("Welcome, {age} year old!"),
        Err(message) => format!("Error: {message}"),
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
    fn messages() {
        assert_eq!(welcome(20), "Welcome, 20 year old!");
        assert_eq!(welcome(-3), "Error: age must be positive");
    }
}
