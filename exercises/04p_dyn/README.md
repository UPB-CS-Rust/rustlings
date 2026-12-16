# Dynamic Dispatch

Generics use *static dispatch*: the compiler knows the concrete type and generates code for it.
Sometimes the concrete type is only known at runtime, or you want to store different types together.
Then you use a **trait object**: `&dyn Trait` or `Box<dyn Trait>`.

A trait object is a pointer to the value plus a pointer to a table of the type's methods (the *vtable*).
Calling a method looks up the right function in that table at runtime (*dynamic dispatch*).

- `Vec<Box<dyn Shape>>` can hold squares and circles together.
- `fn make() -> Box<dyn Animal>` can return different types.
- Only *dyn compatible* traits can be used as trait objects: for example, methods can't return `Self`
  (unless they are excluded with `where Self: Sized`).
- `Box<dyn Error>` can hold any error type.

## Further information

- [Using Trait Objects](https://doc.rust-lang.org/book/ch18-02-trait-objects.html)
- [Dyn compatibility (Reference)](https://doc.rust-lang.org/reference/items/traits.html#dyn-compatibility)
