// Returns the default value of any type (0, false, "", ...).
fn zero<T: Default>() -> T {
    T::default()
}

fn main() {
    // TODO: Fix the compiler errors using the turbofish syntax `::<Type>`
    // (don't add type annotations to the variables).
    let a = zero();
    let b = zero();
    let c = "255".parse().unwrap();

    println!("{a} {b} {c}");
    assert_eq!(size_of_val(&a), 8); // `a` should be an `i64`.
    assert!(!b); // `b` should be a `bool`.
    assert_eq!(size_of_val(&c), 1); // `c` should be a `u8`.
}
