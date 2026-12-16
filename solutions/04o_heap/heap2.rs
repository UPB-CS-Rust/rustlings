// A linked list: either empty (`Nil`), or a number followed by the rest
// of the list.
enum List {
    // The box has a known size (a pointer), so the type has a finite size.
    Cons(i32, Box<List>),
    Nil,
}

// Returns the sum of all numbers in the list.
fn sum(list: &List) -> i32 {
    match list {
        List::Cons(value, rest) => value + sum(rest),
        List::Nil => 0,
    }
}

fn main() {
    // You can optionally experiment here.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_sum() {
        let list = List::Cons(
            1,
            Box::new(List::Cons(2, Box::new(List::Cons(3, Box::new(List::Nil))))),
        );
        assert_eq!(sum(&list), 6);
        assert_eq!(sum(&List::Nil), 0);
    }
}
