trait Speak {
    fn speak(&self) -> &'static str;
}

struct Dog;
struct Cat;

impl Speak for Dog {
    fn speak(&self) -> &'static str {
        "Woof!"
    }
}

impl Speak for Cat {
    fn speak(&self) -> &'static str {
        "Meow!"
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
    fn dog() {
        let dog = Dog;
        assert_eq!(dog.speak(), "Woof!");
    }

    #[test]
    fn cat() {
        let cat = Cat;
        assert_eq!(cat.speak(), "Meow!");
    }
}
