use std::cell::RefCell;

trait Logger {
    // Note: `&self`, not `&mut self`!
    fn log(&self, message: &str);
}

struct MemoryLogger {
    // TODO: Change the type so that `log` can add messages through `&self`.
    messages: Vec<String>,
}

impl Logger for MemoryLogger {
    fn log(&self, message: &str) {
        // TODO: Fix the compiler error.
        self.messages.push(String::from(message));
    }
}

fn process(logger: &impl Logger, order: u32) {
    logger.log(&format!("processing order {order}"));
}

fn main() {
    // You can optionally experiment here.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn logging() {
        // TODO: Fix the test after changing the type of `messages`.
        let logger = MemoryLogger {
            messages: Vec::new(),
        };
        process(&logger, 1);
        process(&logger, 2);
        assert_eq!(
            logger.messages,
            vec!["processing order 1", "processing order 2"]
        );
    }
}
