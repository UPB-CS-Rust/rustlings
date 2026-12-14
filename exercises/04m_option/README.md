# Option

Rust has no `null`. A value that might be missing has the type `Option<T>`:

```rust
enum Option<T> {
    None,
    Some(T),
}
```

The compiler forces you to handle the `None` case before using the value, with `match`, `if let`,
methods like `unwrap_or`, or the `?` operator (which returns `None` early from a function).

## Further information

- [The Option Enum](https://doc.rust-lang.org/book/ch06-01-defining-an-enum.html#the-option-enum-and-its-advantages-over-null-values)
- [Option documentation](https://doc.rust-lang.org/std/option/enum.Option.html)
