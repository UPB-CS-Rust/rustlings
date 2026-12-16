// A linked list: either empty (`Nil`), or a number followed by the rest
// of the list.
// TODO: Fix the compiler error ("recursive type has infinite size").
enum List {
    Cons(i32, List),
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

// TODO: Fix the test after fixing the type.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_sum() {
        let list = List::Cons(1, List::Cons(2, List::Cons(3, List::Nil)));
        assert_eq!(sum(&list), 6);
        assert_eq!(sum(&List::Nil), 0);
    }
}
