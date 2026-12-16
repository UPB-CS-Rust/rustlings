// Parses a setting like "volume=7".
// Errors:
// - "missing =" if there is no `=`,
// - "invalid number" if the part after `=` isn't a number.
fn parse_setting(line: &str) -> Result<(&str, u32), &'static str> {
    let (key, value) = line.split_once('=').ok_or("missing =")?;
    let value = value.parse::<u32>().ok().ok_or("invalid number")?;
    Ok((key, value))
}

// Like `parse_setting`, but only returns the value, or `None` on any error.
fn setting_value(line: &str) -> Option<u32> {
    let (_, value) = parse_setting(line).ok()?;
    Some(value)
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
        assert_eq!(parse_setting("volume=7"), Ok(("volume", 7)));
        assert_eq!(setting_value("brightness=80"), Some(80));
    }

    #[test]
    fn errors() {
        assert_eq!(parse_setting("volume"), Err("missing ="));
        assert_eq!(parse_setting("volume=loud"), Err("invalid number"));
        assert_eq!(setting_value("volume=loud"), None);
    }
}
