# Rust fundamentals lab

An interactive introduction for me when learning about Rust, given I was already
familiar with other languages.

Take the lessons in order, run the examples, and do the exercises. The lab favors
stable, idiomatic Rust over exhaustive coverage. It uses **Rust 1.100.0 and the
2024 edition**, appropriate for December 2026; later stable Rust versions can
also run the code, but the repository pins this toolchain for reproducibility.

## Start here

Open the repository in its devcontainer. The image supplies Rust and Cargo;
[`rust-toolchain.toml`](rust-toolchain.toml) selects the toolchain and components,
and the devcontainer requests the rust-analyzer VS Code extension. On first use,
rustup may need network access to install the pinned toolchain/components. The
first Cargo build also downloads the locked crates from crates.io.

```bash
rustc --version
cargo --version
cargo run --example 01_basics
cargo run -- sample.txt
cargo test
```

The application prints a JSON report with `total_words: 9` and `"rust": 2`.
Commands in the lessons assume the repository root.

You can experiment freely in the examples and use Git to track your changes on
on a separate branch.

## Learning path

| Lesson | Topic | Run |
|---|---|---|
| [1. Toolchain and mental model](docs/01-toolchain.md) | Cargo, packages, crates, builds, editions | `cargo check` |
| [2. Language basics](docs/02-basics.md) | bindings, types, expressions, control flow | `cargo run --example 01_basics` |
| [3. Ownership and borrowing](docs/03-ownership.md) | moves, references, slices, lifetimes | `cargo run --example 02_ownership` |
| [4. Modeling data](docs/04-modeling.md) | structs, enums, pattern matching, modules | `cargo run --example 03_types` |
| [5. Traits and collections](docs/05-traits-collections.md) | generics, traits, closures, iterators | `cargo run --example 04_traits_iterators` |
| [6. Errors and the application](docs/06-errors-application.md) | `Option`, `Result`, `?`, CLI, dependencies | `cargo run --example 05_errors` |
| [7. Testing and daily tooling](docs/07-testing-tooling.md) | unit, integration and doc tests; fmt, Clippy, debugging | `cargo test` |
| [8. Concurrency and ecosystem](docs/08-ecosystem.md) | threads, async, crate selection, next steps | `cargo run --example 06_concurrency` |

Each lesson ends with exercises. These are deliberately open-ended: try the
change, run the indicated command, and use compiler diagnostics and the linked
references to investigate. The source files are the worked examples; the lab
application ties the ideas together.

## Repository map

- [`examples/`](examples/): small, independently runnable programs.
- [`src/lib.rs`](src/lib.rs): reusable word analysis and unit/doc tests.
- [`src/main.rs`](src/main.rs): thin command-line interface.
- [`tests/cli.rs`](tests/cli.rs): external tests of the compiled application.
- [`Cargo.toml`](Cargo.toml) and [`Cargo.lock`](Cargo.lock): declared and resolved dependencies.
- [`sample.txt`](sample.txt): input for the application.

The analyzer splits on whitespace, removes non-alphanumeric characters at token
edges, and lowercases each remaining token. Thus `C++` becomes `c`, while
`can't` stays `can't`. This intentionally simple rule is **not** full Unicode
word segmentation or Unicode case folding.

## Useful references

- [The Rust Programming Language](https://doc.rust-lang.org/stable/book/) (the
  official Book; its current edition covers Rust 2024)
- [Rust by Example](https://doc.rust-lang.org/stable/rust-by-example/)
- [Standard library API docs](https://doc.rust-lang.org/stable/std/)
- [Cargo Guide](https://doc.rust-lang.org/cargo/guide/)
- [Rust edition guide](https://doc.rust-lang.org/edition-guide/)

With the toolchain docs installed, `rustup doc --book` opens the local Book.
