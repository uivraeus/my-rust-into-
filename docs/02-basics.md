# 2. Language basics

Run `cargo run --example 01_basics` and read
[`01_basics.rs`](../examples/01_basics.rs).

## Bindings and types

`let x = 1;` creates an immutable binding; `let mut x = 1;` permits assignment.
This is not deep immutability for all types. A new `let x = ...` can *shadow*
an earlier binding and can even have a different type. `const` is a separately
declared compile-time constant, not just another spelling for immutable `let`.

Rust infers many local types, but function parameters and returns require types.
Common scalars are `bool`, signed/unsigned fixed-width integers (`i32`, `u64`),
`usize` (pointer-sized, commonly used for indexes), `f64`, and `char` (a Unicode
scalar value, not necessarily a user-perceived character). Integer literals
default to `i32` when not otherwise constrained. Tuples, fixed-size arrays
(`[i32; 3]`) and dynamically sized `Vec<i32>` are common compound types.

`String` owns growable UTF-8 bytes; `&str` is a borrowed UTF-8 string slice.
`len()` counts **bytes**. Unlike Python strings, Rust strings cannot be indexed
by an integer; use `chars()` for Unicode scalar values or a suitable crate for
graphemes. See [ownership](03-ownership.md) for what owning/borrowing means.

## Expressions and control flow

Blocks, `if` and `match` are expressions. In a block, the final expression
without a semicolon becomes its value. A semicolon discards that value, making
the statement evaluate to `()`, the unit type. Function bodies return their
final expression, or can use `return` early. This resembles expression-oriented
languages more than C's statement-oriented control flow.

```rust
let temperature = 18;
let label = if temperature >= 20 { "warm" } else { "cool" };
assert_eq!(label, "cool");
```

`if` conditions must be `bool`; there is no general truthiness. Use `for` over
an iterator, `while` for conditional loops and `loop` for an indefinite loop.
Ranges such as `0..3` exclude the end; `0..=3` includes it. `println!` and
`assert_eq!` are macros: `!` is not a function-call decoration.

## Exercises

1. Modify the example to print cubes as well as squares. Run it again.
2. Introduce `let count = "three";` after the numeric count is last used and
   print it. Why does this work without `mut`?
3. Temporarily add a semicolon after `value * value` in `square`. Read the
   compiler's diagnostic from `cargo check --examples`, then undo it.

Next: [3. Ownership and borrowing](03-ownership.md).
