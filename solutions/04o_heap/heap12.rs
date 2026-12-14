use std::cell::RefCell;

trait Logger {
    // Note: `&self`, not `&mut self`!
    fn log(&self, message: &str);
}

struct MemoryLogger {
    messages: RefCell<Vec<String>>,
}

impl Logger for MemoryLogger {
    fn log(&self, message: &str) {
        // `borrow_mut` gives mutable access through a shared reference.
        self.messages.borrow_mut().push(String::from(message));
    }
}

fn process(logger: &impl Logger, order: u32) {
    logger.log(&format!("processing order {order}"));
}

fn main() {
    // You can optionally experiment here.
}

// Don't change the tests!
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn logging() {
        let logger = MemoryLogger {
            messages: RefCell::new(Vec::new()),
        };
        process(&logger, 1);
        process(&logger, 2);
        assert_eq!(
            *logger.messages.borrow(),
            vec!["processing order 1", "processing order 2"]
        );
    }
}
