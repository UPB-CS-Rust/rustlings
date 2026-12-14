use std::collections::HashMap;

trait Command {
    fn run(&self, input: i64) -> i64;
}

struct Double;
struct Negate;

impl Command for Double {
    fn run(&self, input: i64) -> i64 {
        input * 2
    }
}

impl Command for Negate {
    fn run(&self, input: i64) -> i64 {
        -input
    }
}

fn registry() -> HashMap<String, Box<dyn Command>> {
    let mut commands: HashMap<String, Box<dyn Command>> = HashMap::new();
    commands.insert(String::from("double"), Box::new(Double));
    commands.insert(String::from("negate"), Box::new(Negate));
    commands
}

// Runs the commands named in `script` one after another on `input`.
// Returns an error with the unknown command's name if a command doesn't exist.
fn run_script(
    commands: &HashMap<String, Box<dyn Command>>,
    script: &[&str],
    input: i64,
) -> Result<i64, String> {
    let mut value = input;

    for name in script {
        let Some(command) = commands.get(*name) else {
            return Err(String::from(*name));
        };
        value = command.run(value);
    }

    Ok(value)
}

fn main() {
    // You can optionally experiment here.
}

// Don't change the tests!
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scripts() {
        let commands = registry();
        assert_eq!(commands.len(), 2);
        assert_eq!(run_script(&commands, &["double", "double"], 3), Ok(12));
        assert_eq!(run_script(&commands, &["negate", "double"], 5), Ok(-10));
        assert_eq!(run_script(&commands, &[], 7), Ok(7));
    }

    #[test]
    fn unknown() {
        let commands = registry();
        assert_eq!(
            run_script(&commands, &["double", "explode"], 1),
            Err(String::from("explode")),
        );
    }
}
