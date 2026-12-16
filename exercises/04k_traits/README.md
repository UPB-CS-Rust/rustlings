# Traits

A trait defines behavior that different types can share, like an interface in other languages.

```rust
trait Shape {
    fn area(&self) -> f64;
}

impl Shape for Square {
    fn area(&self) -> f64 {
        self.side * self.side
    }
}
```

The functions inside a trait are **methods**: their first parameter is `self`, the value the method is called on.
You call them with the dot syntax: `square.area()`.

- `&self` borrows the value, `&mut self` borrows it mutably and `self` takes ownership.
- Methods can have default implementations in the trait.
- Traits can contain associated functions without `self` (called as `Square::unit()`) and constants.
- Many operators and features of the language are traits: `Display` for `{}`, `Add` for `+`,
  `PartialEq` for `==`, `From` for conversions.

## Further information

- [Traits: Defining Shared Behavior](https://doc.rust-lang.org/book/ch10-02-traits.html)
- [Method Syntax](https://doc.rust-lang.org/book/ch05-03-method-syntax.html)
- [Derivable Traits](https://doc.rust-lang.org/book/appendix-03-derivable-traits.html)
