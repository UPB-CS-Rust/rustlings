// TODO: Fix the compiler errors in the tests by deriving the needed traits.
struct Config {
    name: String,
    retries: u32,
    verbose: bool,
}

fn main() {
    // You can optionally experiment here.
}

// Don't change the tests!
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config() {
        let config = Config::default();
        assert_eq!(config.name, "");
        assert_eq!(config.retries, 0);
        assert!(!config.verbose);
    }

    #[test]
    fn clone_and_compare() {
        let a = Config {
            name: String::from("server"),
            retries: 3,
            verbose: true,
        };
        let mut b = a.clone();
        assert_eq!(a, b);
        b.retries = 5;
        assert_ne!(a, b);
    }
}
