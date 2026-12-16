use std::num::ParseIntError;

// TODO: Fix the compiler error by changing the return type of `main`.
fn main() {
    let width = "12".parse::<u32>()?;
    let height = "5".parse::<u32>()?;

    println!("Area: {}", width * height);
    assert_eq!(width * height, 60);
}
