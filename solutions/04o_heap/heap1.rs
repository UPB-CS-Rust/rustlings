fn main() {
    let boxed = Box::new(41);

    // Dereference the box to get the value on the heap.
    let answer: i32 = *boxed + 1;

    println!("The answer is {answer}");
    assert_eq!(answer, 42);
}
