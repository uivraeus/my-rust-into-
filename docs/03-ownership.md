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

## Slices: borrowing a view

`&str` is a borrowed view of UTF-8 text. A function that only reads text can
accept `&str` instead of taking ownership of a `String`:

```rust
fn greet(name: &str) {
    println!("Hello, {name}!");
}

let owned = String::from("Ada");
greet("Grace"); // a string literal is already an &str
greet(&owned);  // borrow the String as an &str
println!("{owned}"); // still usable
```

Contrast that with `fn greet(name: String)`: calling `greet(owned)` moves the
`String`, so the caller cannot use `owned` afterward. `greet("Grace")` would
not compile because the literal is an `&str`, not a `String`. The caller could
clone `owned` or create a `String` from the literal, but that is unnecessary
allocation just to read the text. Taking `String` is appropriate when the
function needs ownership, for example to store the text independently.

A slice can also refer to part of a string without copying:

```rust
let text = "éclair";
let first = &text[0..2]; // "é" occupies bytes 0 and 1
assert_eq!(first, "é");
// &text[0..1] would panic: byte 1 is inside the UTF-8 encoding of "é".
assert_eq!(text.get(0..1), None); // checked access instead of a panic
```

String slice ranges use **byte offsets**, not character positions. The range
must be in bounds and both ends must be UTF-8 character boundaries. Numeric
byte ranges are fine when those conditions are known, but don't treat arbitrary
character positions as byte offsets. Use `chars()` to iterate over Unicode
scalar values; user-perceived characters (graphemes) can span multiple scalar
values and may need a dedicated crate.

Similarly, `&[T]` borrows a view of elements in an array or vector:
`&numbers[1..3]` views elements at indexes 1 and 2 without copying them.
These indexes count elements, not bytes.

## Lifetimes

Most lifetimes are inferred. For example, with one input reference, Rust can
infer that the returned reference is tied to that input:

```rust
fn first(left: &str) -> &str {
    left
}
```

This inference is called *lifetime elision*. With multiple input references,
Rust cannot generally infer which one the output borrows from. An explicit
lifetime parameter spells out the relationship:

```rust
fn first<'a>(left: &'a str, _right: &str) -> &'a str {
    left
}
```

- `<'a>` declares a lifetime parameter, pronounced "tick a". The name is
  arbitrary: `'text` would work as well.
- `left: &'a str` says `left` is a string reference valid for at least `'a`.
- `-> &'a str` ties the returned reference to that same lifetime. It cannot
  remain usable after the text borrowed by `left` stops being valid.
- `_right` is the parameter's **name**. A leading underscore suppresses the
  unused-variable warning; it has nothing to do with lifetimes. Its reference
  has a separate, inferred lifetime, not the one tied to the return value.

The annotation describes a contract checked at compile time. It does not extend
the lifetime of the input, allocate memory, or introduce a runtime counter.

## Exercises

1. After `let moved = greeting;`, temporarily try `println!("{greeting}");`.
   Run `cargo check --example 02_ownership`, read the move error, then undo it.
2. Make `describe` take `String` instead of `&str` and observe how call sites
   and subsequent uses are affected. Restore the borrowed version.
3. Add a function that accepts `&[i32]` and returns the sum; call it on a
   borrowed vector and an array. Check that both owners remain usable.

Next: [4. Modeling data](04-modeling.md).
