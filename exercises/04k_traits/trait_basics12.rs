#[derive(Debug, PartialEq)]
struct Celsius(f64);

#[derive(Debug, PartialEq)]
struct Fahrenheit(f64);

// TODO: Implement `From<Celsius>` for `Fahrenheit`.

fn main() {
    // You can optionally experiment here.
}

// Don't change the tests!
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from() {
        assert_eq!(Fahrenheit::from(Celsius(100.0)), Fahrenheit(212.0));
    }

    #[test]
    fn into() {
        let f: Fahrenheit = Celsius(-40.0).into();
        assert_eq!(f, Fahrenheit(-40.0));
    }
}
