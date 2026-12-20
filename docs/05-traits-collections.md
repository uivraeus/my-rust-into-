# 5. Traits, collections and iterators

Run `cargo run --example 04_traits_iterators` and read
[`04_traits_iterators.rs`](../examples/04_traits_iterators.rs).

## Traits and generics

A trait describes capabilities a type can implement. `Display` supplies
user-facing `{}` formatting; `Debug` supplies `{:?}` for debugging. Generics
with trait bounds allow the compiler to check that an operation is available:

```rust
use std::fmt::Display;
fn announce<T: Display>(value: T) {
    println!("{value}");
}
```

`impl Display` in an argument is shorthand for an anonymous generic parameter
in many cases. Generics are normally *monomorphized*: the compiler generates
specialized code for concrete types used. `&dyn Display` is different: it is
a borrowed trait object using dynamic dispatch, useful when concrete types
need to vary at runtime. Not every trait supports trait objects.

Derive common traits when their semantics fit: `Debug`, `Clone`, `PartialEq`
and `Eq`, among others. `Copy` means implicit bitwise copying is valid; it is
not the same as `Clone`, and not every type can implement it. Implementing a
trait can also make its methods available through method-call syntax, provided
the trait is in scope.

## Collections

`Vec<T>` is a growable contiguous array; `HashMap<K, V>` is a hash table;
`BTreeMap<K, V>` keeps keys sorted. Lookup with `.get()` yields `Option`,
which makes missing values explicit. The lab uses a `BTreeMap` to keep its
JSON output deterministic. String and vector indexing can panic when invalid;
prefer `.get()` when an index may be absent.

The `entry` API conveniently updates a counter without a separate lookup:

```rust
use std::collections::BTreeMap;
let mut counts = BTreeMap::new();
for word in ["rust", "cargo", "rust"] {
    *counts.entry(word).or_insert(0) += 1;
}
assert_eq!(counts.get("rust"), Some(&2));
```

## Closures and iterators

Closures (`|x| x + 1`) can capture their environment. Iterator adapters such
as `map` and `filter` are lazy; consumers like `collect`, `sum` and `for`
drive them. `.iter()` yields shared references, `.iter_mut()` yields mutable
references, and `.into_iter()` consumes the collection in typical owned
collection use. Exactly what `into_iter()` does depends on the receiver type.
The example's `|&&value|` unpacks the extra reference passed by `filter`;
the next `map` sees the iterator item, so it uses `|&value|`.

The compiler can often infer a collection type, but `collect::<Vec<_>>()` or a
type annotation may be needed. Prefer clear loops when an iterator pipeline
would be harder to read: both are idiomatic.

## Exercises

1. Change the example to keep odd values and square them. Predict the output
   before running it.
2. Count the words in `["a", "b", "a"]` using the `entry` pattern above. Add
   an assertion for a missing key as well as an existing key.
3. Replace `.iter()` with `.into_iter()` on a `Vec`, then try using the vector
   afterward. Read the move diagnostic and switch back to borrowing.

Next: [6. Errors and the application](06-errors-application.md).
