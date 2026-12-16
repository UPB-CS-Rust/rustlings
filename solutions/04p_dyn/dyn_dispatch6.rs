use std::error::Error;

// Parses "<width>x<height>" (for example "1920x1080") and returns the number
// of pixels.
fn pixels(resolution: &str) -> Result<u32, Box<dyn Error>> {
    let Some((width, height)) = resolution.split_once('x') else {
        return Err("expected <width>x<height>".into());
    };

    // `?` converts the `ParseIntError` into a `Box<dyn Error>`.
    let width = width.parse::<u32>()?;
    let height = height.parse::<u32>()?;

    Ok(width * height)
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
        assert_eq!(pixels("1920x1080").unwrap(), 2_073_600);
    }

    #[test]
    fn invalid() {
        let error = pixels("1920").unwrap_err();
        assert_eq!(error.to_string(), "expected <width>x<height>");

        let error = pixels("axb").unwrap_err();
        assert_eq!(error.to_string(), "invalid digit found in string");
    }
}
