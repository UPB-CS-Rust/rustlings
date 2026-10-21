const GREETING: &str = "Hello";

fn main() {

    println!("{GREETING} has {} letters", greeting_len());
    assert_eq!(greeting_len(), 5);
}

fn greeting_len() -> usize {
    // TODO: `GREETING` isn't visible here. Move its declaration so that
    // both functions can use it.
    GREETING.len()
}
