trait Counter {
    // TODO: Fix the compiler error. `click` needs to change the counter.
    fn click(&self);
    fn value(&self) -> u32;
}

struct Clicker {
    count: u32,
}

impl Counter for Clicker {
    fn click(&self) {
        self.count += 1;
    }

    fn value(&self) -> u32 {
        self.count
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
    fn clicking() {
        let mut clicker = Clicker { count: 0 };
        clicker.click();
        clicker.click();
        clicker.click();
        assert_eq!(clicker.value(), 3);
    }
}
