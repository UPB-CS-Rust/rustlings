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

// TODO: Implement the trait `Speak` for `Cat`. A cat says "Meow!".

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
