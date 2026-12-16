trait Animal {
    fn sound(&self) -> &'static str;
}

struct Dog;
struct Cat;

impl Animal for Dog {
    fn sound(&self) -> &'static str {
        "Woof"
    }
}

impl Animal for Cat {
    fn sound(&self) -> &'static str {
        "Meow"
    }
}

// The concrete type is decided at runtime, so we return a trait object.
fn adopt(likes_quiet: bool) -> Box<dyn Animal> {
    if likes_quiet {
        Box::new(Cat)
    } else {
        Box::new(Dog)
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
    fn adopting() {
        assert_eq!(adopt(true).sound(), "Meow");
        assert_eq!(adopt(false).sound(), "Woof");
    }
}
