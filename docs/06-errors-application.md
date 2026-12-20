# 6. Errors and the application

Run `cargo run --example 05_errors` and read
[`05_errors.rs`](../examples/05_errors.rs).

## Recoverable errors

Rust commonly returns `Result<T, E>` instead of throwing exceptions:
`Ok(value)` for success, `Err(error)` for failure. Match it, transform it with
methods such as `map`, or propagate it with `?`. In a function returning a
compatible `Result`, `?` unwraps `Ok` or returns an `Err` early (with an error
conversion where applicable). It is not a silent fallback. `Option` also
supports `?` in compatible functions, propagating `None`.

`unwrap()` and `expect("context")` panic on failure; they can be reasonable in
tests or when a well-explained invariant is truly guaranteed, but don't use
them as routine error handling for user input. Panics are for unrecoverable
bugs/invariants; they are not the usual equivalent of a recoverable exception.

The example doubles a parsed `i32`; its small inputs avoid integer overflow.
For untrusted numbers in production, decide how to handle overflow, e.g.
using `checked_mul`.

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
