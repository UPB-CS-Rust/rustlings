# Dynamic Memory Allocation

Values on the stack must have a size known at compile time and only live until the end of their function.
The heap stores data whose size is only known at runtime or that must be shared.
In Rust, heap memory is always owned by a value, which frees it automatically when it is dropped.

- `Box<T>`: one value on the heap (recursive types, large values, trait objects).
- `Vec<T>`: a growable array.
- `String`: a growable UTF-8 text.
- `HashMap<K, V>`: key-value pairs.
- `Rc<T>`: several owners of the same value (reference counting).
- `RefCell<T>`: changing a value through a shared reference, with the borrowing rules checked at runtime.
- `Rc<RefCell<T>>`: several owners that can all change the value.

## Further information

- [Common Collections](https://doc.rust-lang.org/book/ch08-00-common-collections.html)
- [Smart Pointers](https://doc.rust-lang.org/book/ch15-00-smart-pointers.html)
