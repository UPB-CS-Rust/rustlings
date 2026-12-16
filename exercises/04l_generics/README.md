# Generics

Generics let you write code once for many types. A function, struct, enum or trait implementation
can have type parameters: `fn largest<T: PartialOrd>(items: &[T]) -> &T`.

- **Trait bounds** (`T: PartialOrd`) restrict which types are allowed and make the trait's methods
  and operators available inside the function.
- Several bounds are combined with `+`, long lists go into a `where` clause.
- `impl Trait` is a short form for a generic parameter or an unnamed return type.
- Array lengths can be generic too: `fn sum<const N: usize>(a: [i32; N])`.

The compiler generates a separate copy of generic code for each concrete type (monomorphization),
so generics have no runtime cost.

## Further information

- [Generic Data Types](https://doc.rust-lang.org/book/ch10-01-syntax.html)
- [Traits as Parameters](https://doc.rust-lang.org/book/ch10-02-traits.html#traits-as-parameters)
