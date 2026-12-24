# 1. Toolchain and mental model

Rust is a statically typed, ahead-of-time compiled language. Its default safe
subset checks ownership, borrowing, data races and many other invariants at
compile time. It does not use a garbage collector; values are normally cleaned
up deterministically when their owners go out of scope. Rust is not simply
"C++ with a different syntax": ownership is part of the type system.
`unsafe` enables certain operations outside those guarantees; it does not turn
off the borrow checker, and it is not needed for this lab.

## Cargo in practice

```bash
rustc --version
cargo --version
rustup show
cargo check
cargo build
cargo run -- sample.txt
cargo run --example 01_basics
cargo build --release
```

`cargo check` checks code without producing a final executable and is useful for
fast feedback. `build` creates a debug-profile executable under `target/debug/`;
`run` builds if necessary and runs it. `--` separates Cargo options from program
arguments. `--release` enables the optimized release profile, trading longer
builds for optimized output. `target/` is generated and ignored by Git.

Cargo also manages dependencies, tests, examples and documentation. `rustc` is
the compiler, `rustup` manages toolchains and components, `rustfmt` formats
code, Clippy provides extra lints, and rust-analyzer powers editor feedback.

## Packages, crates and modules

| Term | Meaning in this lab |
|---|---|
| Package | The unit described by [`Cargo.toml`](../Cargo.toml), called `word-lab`. |
| Crate | A compilation unit. `src/lib.rs` is a library crate; `src/main.rs` is a binary crate. The library's Rust name is `word_lab`. |
| Target | A library, binary, example, test, etc. that Cargo can build. |
| Module | A namespace and privacy boundary *within* a crate. |
| Workspace | A collection of packages sharing a workspace configuration and normally a lockfile; this lab is one package, not a multi-package workspace. |

An **edition** opts a crate into a compatible set of language conventions and
changes. The 2024 edition was introduced in Rust 1.85; it is not a compiler
version. Crates using different editions can depend on one another. The
repository pins Rust 1.100.0 in [`rust-toolchain.toml`](../rust-toolchain.toml);
the devcontainer image tag can move, but rustup selects the pinned version in
this directory. A first build needs access to crates.io unless dependencies are
already cached.

## Example targets

Cargo automatically discovers the Rust files in [`examples/`](../examples/).
Each is a separate executable target with its own `main`:

```bash
cargo run --example 01_basics  # run examples/01_basics.rs
cargo check --examples         # check all example targets
```

Examples belong to the same package and use its `Cargo.toml` and `Cargo.lock`.
They can use both `[dependencies]` and `[dev-dependencies]`, and the package's
public library API via `word_lab::...`. Each example is a separate crate, so
it cannot access private library items or items in the main binary directly.
`cargo test` compiles examples by default, helping catch outdated examples, but
does not normally run their `main` functions.

## Exercises

1. Run the commands above. Locate the built executable and run
   `target/debug/word-lab sample.txt`. Compare its output with `cargo run`.
2. Read the `[package]` and `[dependencies]` sections in the manifest. Find the
   corresponding resolved crates in `Cargo.lock`; do not edit the lockfile.
3. Run `cargo new --bin /tmp/rust-hello` and inspect the generated layout.
   `cargo run --manifest-path /tmp/rust-hello/Cargo.toml` runs it.

Next: [2. Language basics](02-basics.md).
