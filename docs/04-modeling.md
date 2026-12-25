# 4. Modeling data

Run `cargo run --example 03_types` and read
[`03_types.rs`](../examples/03_types.rs).

## Structs and enums

A `struct` groups fields. Add behavior with an `impl` block; methods use
`&self`, `&mut self`, or `self` depending on whether they borrow, mutate, or
consume the receiver. An associated function such as `String::from` has no
receiver. `#[derive(Debug)]` implements a debugging representation so a value
can be printed with `{:?}`.

> **Syntax note:** `#[...]` is a Rust *attribute*, attached to the item that
> follows it. `derive` asks the compiler to generate trait implementations;
> `Debug` is the trait here. Other attributes use the same syntax, such as
> `#[test]` for a test function and `#[cfg(test)]` for test-only code.

Rust enums are **sum types**, not just named integer constants: each variant
can have different associated data. `State::Todo` and
`State::Done { minutes: 5 }` represent mutually exclusive cases. `match` must
be exhaustive and destructures variants. Matching `&task.state` borrows instead
of moving the state out of a borrowed task.

`Option<T>` is the standard optional value: `Some(value)` or `None`. It makes
absence explicit instead of relying on null. `Result<T, E>` similarly represents
success or failure and is covered in [lesson 6](06-errors-application.md).

## Matching one pattern with `if let`

In the example, `tasks.first()` returns an `Option<&Task>`: `Some` containing
a reference to the first task, or `None` if the collection is empty.

```rust
let first = tasks.first();
if let Some(task) = first {
    println!("First: {}", task.title);
}
```

Read this as: **if `first` matches `Some(task)`, bind the contained reference
to `task` and run the block**. If it is `None`, the block is skipped. The
binding `task` is available inside the block.

The `let` introduces a binding just as in `let name = value`, but `Some(task)`
is a pattern that might not match. This is special conditional syntax, not an
assignment converted to a boolean. Here it is shorthand for a `match`:

```rust
match first {
    Some(task) => {
        println!("First: {}", task.title);
    }
    None => {}
}
```

Use `match` when you want to handle multiple cases explicitly; use `if let`
when one pattern is the focus. An optional `else` block can handle a mismatch.
You can test `first.is_some()` or `first.is_none()` if you only need a
boolean, but that doesn't extract the value: `first` remains an `Option`.
`if let` both checks the variant and gives you its contents.

## Modules and visibility

Items are private by default. `pub` exposes an item subject to the visibility
of its containing module; fields need their own `pub`. `use` introduces a path
into scope; it does not create a module or import a dependency into the manifest.
`crate::` starts at the current crate root, `super::` at the parent module.
For example:

```rust
mod geometry {
    pub struct Point {
        pub x: i32,
        pub y: i32,
    }
}
use crate::geometry::Point;
let origin = Point { x: 0, y: 0 };
assert_eq!(origin.x + origin.y, 0);
```

A module can live inline or in a file such as `src/geometry.rs` declared with
`mod geometry;`. In this lab the binary accesses public library items through
the separate library crate path `word_lab::analyze`, not `crate::analyze`.

## Exercises

1. Add a `State::InProgress` variant. Let the compiler identify the `match`
   arms that need updating; run the example.
2. Add an `impl Task` method that reports whether a task is done. Call it for
   each task without consuming the array.
3. In `src/lib.rs`, find `Report` and identify which names are part of the
   public API. Try removing a field's `pub`, run `cargo test`, then restore it.

Next: [5. Traits and collections](05-traits-collections.md).
