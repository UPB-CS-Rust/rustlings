use std::cell::RefCell;

fn main() {
    let account = RefCell::new(100);

    // TODO: This panics at runtime. Fix it by changing only this line.
    let current = account.borrow();

    *account.borrow_mut() += 50;

    println!("Before: {current}, after: {}", account.borrow());
    assert_eq!(*account.borrow(), 150);
}
