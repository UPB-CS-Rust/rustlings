// Checks an age entered by a user:
// - Ages above 150 are invalid: "age is too high"
// - Ages below 1 are invalid: "age must be positive"
// - Otherwise, the age is returned unchanged.
// TODO: Fix the return type and implement the function.
fn check_age(age: i32) -> i32 {
    age
}

fn main() {
    // You can optionally experiment here.
}

// Don't change the tests!
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid() {
        assert_eq!(check_age(30), Ok(30));
        assert_eq!(check_age(1), Ok(1));
    }

    #[test]
    fn invalid() {
        assert_eq!(check_age(200), Err(String::from("age is too high")));
        assert_eq!(check_age(0), Err(String::from("age must be positive")));
    }
}
