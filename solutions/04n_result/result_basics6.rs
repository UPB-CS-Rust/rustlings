use std::num::ParseIntError;

#[derive(Debug, PartialEq)]
enum OrderError {
    NotANumber(ParseIntError),
    TooMany,
}

// `?` uses this implementation to convert the error.
impl From<ParseIntError> for OrderError {
    fn from(e: ParseIntError) -> Self {
        OrderError::NotANumber(e)
    }
}

// Parses the quantity of an order. At most 10 items can be ordered.
fn parse_quantity(text: &str) -> Result<u32, OrderError> {
    let quantity = text.parse::<u32>()?;

    if quantity > 10 {
        return Err(OrderError::TooMany);
    }

    Ok(quantity)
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
        assert_eq!(parse_quantity("3"), Ok(3));
    }

    #[test]
    fn too_many() {
        assert_eq!(parse_quantity("11"), Err(OrderError::TooMany));
    }

    #[test]
    fn not_a_number() {
        let error = "x".parse::<u32>().unwrap_err();
        assert_eq!(parse_quantity("x"), Err(OrderError::NotANumber(error)));
    }
}
