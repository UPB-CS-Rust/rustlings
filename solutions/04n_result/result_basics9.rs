// Parses a port number. Valid ports are 1 to 65535.
fn parse_port(text: &str) -> Result<u16, String> {
    let port = match text.parse::<u16>() {
        Ok(port) => port,
        Err(e) => return Err(format!("invalid port: {e}")),
    };

    if port == 0 {
        return Err(String::from("port 0 is not allowed"));
    }

    Ok(port)
}

// Returns the port, or 8080 if `text` isn't a valid port.
fn port_or_default(text: &str) -> u16 {
    parse_port(text).unwrap_or(8080)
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
        assert_eq!(parse_port("443"), Ok(443));
        assert_eq!(port_or_default("3000"), 3000);
    }

    #[test]
    fn invalid() {
        assert!(parse_port("0").is_err());
        assert!(parse_port("70000").is_err());
        assert!(parse_port("http").is_err());
        assert_eq!(port_or_default("http"), 8080);
    }
}
