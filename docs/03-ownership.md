# 3. Ownership and borrowing

Run `cargo run --example 02_ownership` and read
[`02_ownership.rs`](../examples/02_ownership.rs). This is the biggest conceptual
shift for most experienced programmers.

## Own, move, borrow

An owned value has an owner; when the owner goes out of scope, Rust drops it.
Resources such as a `String`'s heap allocation are released by its `Drop`
behavior. Assigning or passing a non-`Copy` value by value generally **moves**
it: the previous binding cannot be used afterwards. This avoids two owners
accidentally freeing the same allocation. A move need not physically copy the
heap data. Types like integers implement `Copy`; assignment copies them and
the original remains usable. `clone()` explicitly creates another value and
can be expensive; use it when an independent owned copy is what you want.

`&T` borrows shared access; `&mut T` borrows exclusive access. Many shared
references may coexist, or one exclusive mutable reference may exist, subject
to the compiler's lifetime analysis. In particular you cannot use the owner
in a conflicting way while a borrow is live. A reference must always point to
valid data. The borrow's lifetime often ends at its last use rather than at the
end of the surrounding block.

```rust
let mut name = String::from("Ada");
let view: &str = &name; // borrows the String as a str slice
println!("{view}");    // last use of this borrow
name.push_str(" Lovelace"); // now an exclusive borrow is possible
```

These are not C++ references with unchecked lifetime: the compiler enforces
that a reference cannot outlive its referent. Rust references are non-null;
use `Option<&T>` to represent an optional reference. Interior-mutability types
have additional rules; `&T` should not be read as a promise of universal deep
immutability.

## Slices and lifetimes

`&str` and `&[T]` borrow a view into a string or sequence. Prefer `&str` for a
function that only reads text, because callers can pass string literals and
borrowed `String`s. Slicing strings uses byte offsets, and invalid UTF-8
boundaries panic; avoid arbitrary numeric string slices.

Most lifetimes are inferred. Explicit lifetime parameters describe relationships
between references; they don't extend the lifetime of an input:

```rust
fn first<'a>(left: &'a str, _right: &str) -> &'a str {
    left
}
```

The result cannot outlive `left`. Think of this as a contract checked at
compile time, not an allocation or a runtime lifetime counter.

## Exercises

1. After `let moved = greeting;`, temporarily try `println!("{greeting}");`.
   Run `cargo check --example 02_ownership`, read the move error, then undo it.
2. Make `describe` take `String` instead of `&str` and observe how call sites
   and subsequent uses are affected. Restore the borrowed version.
3. Add a function that accepts `&[i32]` and returns the sum; call it on a
   borrowed vector and an array. Check that both owners remain usable.

Next: [4. Modeling data](04-modeling.md).
