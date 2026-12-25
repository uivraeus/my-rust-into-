# 6. Errors and the application

Run `cargo run --example 05_errors` and read
[`05_errors.rs`](../examples/05_errors.rs).

## Recoverable errors

Rust commonly returns `Result<T, E>` instead of throwing exceptions:
`Ok(value)` for success, `Err(error)` for failure. Match it, transform it with
methods such as `map`, or propagate it with `?`.

### `?` with `Result`: propagate, sometimes converting the error

In a function returning `Result`, `?` has two outcomes:

- If the expression is `Ok(value)`, `?` produces `value` and execution
  continues.
- If it is `Err(error)`, the function returns early with that error. If the
  function's error type differs from the expression's error type, Rust
  converts it using the standard `From` conversion when one is available.

The example's `input.parse()` returns `Result<i32, ParseIntError>`, while
`double_number` returns `Result<i32, Box<dyn Error>>`:

```rust
use std::error::Error;

fn double_number(input: &str) -> Result<i32, Box<dyn Error>> {
    let number: i32 = input.parse()?;
    Ok(number * 2)
}
```

For `"21"`, parsing returns `Ok(21)`, so `?` gives `21` and the function
returns `Ok(42)`. For `"oops"`, parsing returns `Err(ParseIntError)`. Since
that error can be converted into `Box<dyn Error>`, `?` returns it from
`double_number` and the caller can handle or display it. This broad boxed
error type is convenient for a small application that may encounter different
errors; libraries often define a more specific error type. Conversion is not
automatic for every pair of error types: a suitable `From` implementation
must exist, otherwise the compiler reports a type mismatch.

`?` is not a silent fallback: it propagates failure to the caller. The caller
decides whether to handle it, add context, or propagate it again.

### `?` with `Option`: propagate absence

`Option` supports `?` in a function that itself returns `Option`. If an
expression is `Some(value)`, `?` produces `value`; if it is `None`, the
function immediately returns `None`. It does not create an error:

```rust
fn first_word(text: &str) -> Option<&str> {
    let word = text.split_whitespace().next()?;
    Some(word)
}
```

`split_whitespace().next()` returns `None` for text with no words. In that case
the function exits at `?`; otherwise `word` is the first word and the function
returns `Some(word)`. Compare the return type: `?` with `Result` propagates an
error, while `?` with `Option` propagates absence. `Option` and `Result` are
separate types, so `?` does not implicitly turn one into the other.

`unwrap()` and `expect("context")` panic on failure; they can be reasonable in
tests or when a well-explained invariant is truly guaranteed, but don't use
them as routine error handling for user input. Panics are for unrecoverable
bugs/invariants; they are not the usual equivalent of a recoverable exception.

The example demonstrates both forms: it doubles a parsed `i32` and finds the
first word of a string. Its small numeric inputs avoid integer overflow. For
untrusted numbers in production, decide how to handle overflow, e.g. using
`checked_mul`.

## Follow a real flow

```bash
cargo run -- sample.txt
cargo run -- missing-file.txt
cargo run
```

Start at [`src/main.rs`](../src/main.rs): it checks for exactly one path,
reads UTF-8 text with `fs::read_to_string`, calls the library, then serializes
the report to JSON. Missing/extra arguments, file errors, invalid UTF-8 and
serialization errors produce a nonzero exit; `?` passes errors to `main`.
`Box<dyn Error>` is a convenient heterogeneous error type for this small
application, not a prescription for every library API. A larger application
may want structured errors and more contextual messages.

In [`src/lib.rs`](../src/lib.rs), `analyze(&str) -> Report` borrows the input
and returns owned counts. `trim_matches` drops punctuation at token boundaries;
the exact intentionally limited tokenization rule is in the README. The map
is ordered, making the displayed keys deterministic. `#[derive(Serialize)]`
generates serialization support for `Report`.

## Dependencies and Cargo

[`Cargo.toml`](../Cargo.toml) declares `serde` with its `derive` feature and
`serde_json`. Cargo resolves compatible versions and records exact selections
in [`Cargo.lock`](../Cargo.lock); the lockfile is committed for reproducible
resolution. A requirement such as `"1"` is a compatible version range, not an
exact pin. `cargo tree` shows the dependency graph; `cargo update` deliberately
updates the lockfile within manifest constraints. Cargo features are additive
compile-time options selected for dependencies. They are not runtime flags.

`cargo add <crate>` edits the manifest; `cargo doc --open` builds documentation
for this package and its dependencies. Check a crate's documentation, license,
maintenance, version requirements and security posture before adopting it.
Downloading dependencies runs third-party build scripts/procedural macros as
part of the build, so dependency selection is a trust decision.

## Exercises

1. Run the three application commands above. For each, explain whether the
   program succeeds and what happens to its exit status.
2. Add a public `unique_words` field to `Report`, computed from `counts.len()`.
   Update the construction and tests, then run `cargo test` and the application.
3. Examine `cargo tree -e features`. Identify why the `serde` derive macro is
   available. Do not edit the generated lockfile manually.

Next: [7. Testing and daily tooling](07-testing-tooling.md).
