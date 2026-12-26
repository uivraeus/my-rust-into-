# 5. Traits, collections and iterators

Run `cargo run --example 04_traits_iterators` and read
[`04_traits_iterators.rs`](../examples/04_traits_iterators.rs). This lesson
introduces three connected ideas: traits describe capabilities, collections
hold groups of values, and iterators process those values.

## Traits: capabilities a type can provide

A **trait** names a capability that a type can provide. For example, the
standard-library `Display` trait means a value can be formatted for ordinary,
user-facing output with `{}`:

```rust
use std::fmt::Display;

fn show<T: Display>(value: T) {
    println!("{value}");
}

show(42);                 // integers implement Display
show("hello");            // string slices implement Display
show(String::from("hi")); // owned strings implement Display
```

Read `T: Display` as “the type `T` must implement `Display`.” `T` is a
placeholder for a concrete type; the compiler infers it separately at each
call. This lets one function accept different types without giving up static
type checking. The body can use any operation promised by `Display`, such as
the `{}` formatting above. If you try `show(vec![1, 2])`, the compiler reports
that `Vec<i32>` does not implement `Display`.

This is the key link between generics and traits: **a generic function can
operate on many types, and trait bounds state what those types must support**.
You may also see `fn show(value: impl Display)`, which is shorthand for a
generic parameter with that bound in this argument position.

### Defining a trait: Rust's interface-like mechanism

Traits also fill much of the role of interfaces in C# or Go: you can define
the behavior a type must provide, then write code against that behavior
instead of a particular type.

```rust
trait Greet {
    fn greet(&self) -> String;
}

struct Person {
    name: String,
}

impl Greet for Person {
    fn greet(&self) -> String {
        format!("Hello, {}!", self.name)
    }
}

fn welcome<T: Greet>(value: &T) {
    println!("{}", value.greet());
}

let person = Person { name: "Ada".into() };
welcome(&person); // Hello, Ada!
```

`trait Greet` declares a required method; `impl Greet for Person` supplies
its implementation for `Person`. Contrast `impl Person { ... }` from lesson 4,
which defines methods directly on the type rather than implementing a trait.
`welcome` accepts a borrowed value of any concrete type implementing `Greet`.
Unlike Go's implicit interface satisfaction, this trait implementation is
explicit. Traits can also provide default method implementations.

### Static and dynamic dispatch

The generic `welcome<T: Greet>` uses **static dispatch**: at each call the
compiler knows the concrete type. Rust normally specializes generic code for
the concrete types used; this is called *monomorphization*.

If the concrete type needs to vary at runtime, a *trait object* provides
interface-like dynamic dispatch. Using the `Greet` and `Person` definitions
above:

```rust
struct Robot;

impl Greet for Robot {
    fn greet(&self) -> String {
        "Beep!".into()
    }
}

fn welcome_dynamic(value: &dyn Greet) {
    println!("{}", value.greet());
}

let person = Person { name: "Ada".into() };
let robot = Robot;
let greeters: Vec<&dyn Greet> = vec![&person, &robot];
for greeter in greeters {
    welcome_dynamic(greeter); // Hello, Ada! then Beep!
}
```

`&dyn Greet` is a borrowed trait object: the vector holds references to
different concrete types, and the appropriate `greet` implementation is
selected at runtime. It does not own the referenced values; an owned trait
object can use `Box<dyn Greet>` instead. Not every trait supports trait
objects: for example, methods that return `Self` without an appropriate
restriction cannot be called through `dyn Trait`. See the
[trait-object rules](https://doc.rust-lang.org/reference/items/traits.html#dyn-compatibility)
when you encounter that constraint.

Traits also explain method calls such as `.into()`. In
[`03_types.rs`](../examples/03_types.rs), `"Learn borrowing".into()` converts
a string slice into the `String` required by the `title` field. `.into()` is
a method provided by the `Into` trait; its destination type is inferred from
the field. `String::from("Learn borrowing")` expresses the same conversion
with the destination type written explicitly. If the destination is not
otherwise clear, add a type annotation or use `String::from`.

Other commonly seen traits include:

- `Debug`: developer-oriented formatting with `{:?}`; often added with
  `#[derive(Debug)]`.
- `Clone`: explicitly make another value with `.clone()`.
- `PartialEq`: compare values with `==` and `!=`; `Eq` adds the stronger
  equality guarantee for types where it applies.

Deriving a trait is appropriate when its standard behavior matches the meaning
of your type. For example, a struct can derive `Debug` for convenient
diagnostics. Not every trait can be derived or is appropriate for every type.

## Collections

Collections hold multiple values:

| Type | What it is | Typical use |
|---|---|---|
| `[T; N]` | Fixed-size array | A small, known number of elements |
| `Vec<T>` | Growable contiguous sequence | A list whose size can change |
| `HashMap<K, V>` | Hash table | Look up a value by key |
| `BTreeMap<K, V>` | Sorted map | Look up by key and iterate in key order |

Indexing, such as `values[0]`, panics if the index is out of bounds.
`.get(index)` instead returns `Option<&T>`: `Some(&value)` when present, or
`None` when absent. That makes it useful when an index may not exist.

For counting values, a map's `entry` API avoids a separate “does this key
exist?” check:

```rust
use std::collections::BTreeMap;

let mut counts = BTreeMap::new();
for word in ["rust", "cargo", "rust"] {
    *counts.entry(word).or_insert(0) += 1;
}
assert_eq!(counts.get("rust"), Some(&2));
```

`entry(word)` gives access to the entry for that key.
`or_insert(0)` inserts `0` if the key is new and returns a mutable reference
to its count. `*` dereferences that reference so `+= 1` updates the count
itself. The assertion uses `.get()` and gets a reference to `2`.

The lab uses a `BTreeMap` for its report so words appear in sorted order and
the JSON output is deterministic. A `HashMap` is often a good default when
key order does not matter.

## Closures and iterators

A **closure** is a function-like value. Its parameters go between vertical
bars: `|value| value * 2`. Closures can also use values from the surrounding
scope; this is called *capturing*.

An **iterator** produces values one at a time. The methods `.map()` and
`.filter()` are iterator *adapters*: they describe transformations but are
lazy, so they don't do the work until a consumer asks for values. Common
consumers include `collect()` (build a collection), `sum()`, and a `for` loop.

Here is the example's pipeline:

```rust
let values = [1, 2, 3, 4, 5];
let doubled_even: Vec<i32> = values
    .iter()
    .copied()
    .filter(|value| *value % 2 == 0)
    .map(|value| value * 2)
    .collect();
```

Read it as: **borrow the array's elements, copy the integer values, keep
evens, double them, and collect them into a vector**. The type at each step
helps explain the syntax:

1. `.iter()` produces an iterator over `&i32` references to the array elements.
   It borrows the array rather than consuming it.
2. `.copied()` turns each `&i32` into an `i32`. This is a cheap copy because
   integers implement `Copy`.
3. `.filter(...)` keeps values for which the closure returns `true`. Its
   predicate receives a reference to each iterator item, so `value` is `&i32`
   here and `*value` dereferences it to an `i32` for the even-number check.
4. `.map(...)` transforms each remaining `i32` into a doubled `i32`.
5. `.collect()` consumes the iterator to build the `Vec<i32>`. The type
   annotation on `doubled_even` tells Rust which collection to build.

The original `values` array is still usable because `.iter()` borrowed it,
and copying its `i32` elements did not move them. The call to `show` in the
example formats the resulting vector and prints it.

For comparison, the same operation can be written as a loop:

```rust
let mut doubled_even = Vec::new();
for value in values {
    if value % 2 == 0 {
        doubled_even.push(value * 2);
    }
}
```

Both styles are idiomatic. Prefer whichever makes the intent clearest; you
don't need to turn every loop into an iterator chain.

### Borrowing or consuming a collection

- `.iter()` yields shared references (`&T`), so the collection remains
  available.
- `.iter_mut()` yields mutable references (`&mut T`), so you can update
  elements without taking ownership of the collection.
- `.into_iter()` yields items by value and, for an owned `Vec<T>`, consumes
  the vector. Afterward the original vector cannot be used. The exact behavior
  depends on the receiver type, especially for arrays and references.

Use `.into_iter()` when the operation should take ownership; use `.iter()` or
`.iter_mut()` when you want to borrow. This is the same ownership distinction
covered in [lesson 3](03-ownership.md).

## Exercises

1. In the example, change the pipeline to keep odd values and square them.
   Predict the output before running it.
2. Try `show(vec![1, 2])` in the example. Read the compiler error, then remove
   the call. Why does `Vec<i32>` not satisfy the function's bound?
3. Count the words in `["a", "b", "a"]` using the `entry` pattern above. Add
   assertions for both an existing key and a missing key.
4. Replace `.iter()` with `.into_iter()` on an owned `Vec`, then try using the
   vector afterward. Read the move diagnostic and switch back to borrowing.

Next: [6. Errors and the application](06-errors-application.md).
