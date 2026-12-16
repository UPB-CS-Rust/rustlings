# Result

Operations that can fail return a `Result<T, E>`:

```rust
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

- Handle the error with `match`, or propagate it to the caller with `?`.
- The error type can be a `String`, a library error like `ParseIntError` or your own enum.
- Implementing `From<OtherError>` for your error type lets `?` convert errors automatically.
- Panicking (`unwrap`, `expect`, `panic!`) is for bugs, `Result` is for errors that can happen in normal use.

## Further information

- [Recoverable Errors with Result](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html)
- [To panic! or Not to panic!](https://doc.rust-lang.org/book/ch09-03-to-panic-or-not-to-panic.html)
