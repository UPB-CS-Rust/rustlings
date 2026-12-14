use std::num::ParseIntError;

fn main() -> Result<(), ParseIntError> {
    let width = "12".parse::<u32>()?;
    let height = "5".parse::<u32>()?;

    println!("Area: {}", width * height);
    assert_eq!(width * height, 60);

    Ok(())
}
