trait Named {
    fn name(&self) -> String;
}

trait Greeter: Named {
    fn greet(&self) -> String {
        format!("Hi, I'm {}!", self.name())
    }
}

struct Robot {
    model: &'static str,
}

impl Greeter for Robot {}

// `Greeter` requires `Named`.
impl Named for Robot {
    fn name(&self) -> String {
        String::from(self.model)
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
    fn robot() {
        let r = Robot { model: "R2-D2" };
        assert_eq!(r.name(), "R2-D2");
        assert_eq!(r.greet(), "Hi, I'm R2-D2!");
    }
}
