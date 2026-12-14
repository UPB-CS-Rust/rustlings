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

// TODO: Fix the compiler error by returning a trait object.
fn adopt(likes_quiet: bool) -> impl Animal {
    if likes_quiet { Cat } else { Dog }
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
