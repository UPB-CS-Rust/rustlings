trait Greet {
    fn name(&self) -> String;

    // Default implementation.
    fn greet(&self) -> String {
        format!("Hello, {}!", self.name())
    }
}

struct Person {
    name: String,
}

struct Robot {
    id: u32,
}

impl Greet for Person {
    fn name(&self) -> String {
        self.name.clone()
    }
}

impl Greet for Robot {
    fn name(&self) -> String {
        format!("Robot #{}", self.id)
    }

    // Overrides the default implementation.
    fn greet(&self) -> String {
        format!("BEEP. I AM {}.", self.name())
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
    fn person() {
        let p = Person {
            name: String::from("Ana"),
        };
        assert_eq!(p.greet(), "Hello, Ana!");
    }

    #[test]
    fn robot() {
        let r = Robot { id: 42 };
        assert_eq!(r.greet(), "BEEP. I AM Robot #42.");
    }
}
