fn main() {
    let boxed = Box::new(41);

    // TODO: Fix the compiler error.
    let answer: i32 = boxed + 1;

    println!("The answer is {answer}");
    assert_eq!(answer, 42);
}
