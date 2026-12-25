# 7. Testing and daily tooling

```bash
cargo test
cargo test --lib
cargo test --test cli
cargo test --doc
cargo test counts_words -- --nocapture
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
```

`cargo test` builds and runs the applicable targets and documentation tests.
The first `--` separates options passed to Cargo from options passed to the test
binary; `--nocapture` shows output that the harness normally captures. A name
before `--` filters tests by substring. Tests normally run in parallel, so avoid
uncoordinated shared state and fixed temporary paths.

## Three levels in this repository

1. **Unit tests** live in a `#[cfg(test)] mod tests` beside the implementation
   in [`src/lib.rs`](../src/lib.rs). They can access private items in the parent
   module. `#[test]` marks each test; `assert!`, `assert_eq!` and `assert_ne!`
   fail by panicking. Tests can also return `Result` and use `?`.
2. **Integration tests** in [`tests/cli.rs`](../tests/cli.rs) are separate
   crates. Cargo recognizes this file as an integration-test target because it
   is directly under the conventional `tests/` directory; the target name is
   `cli`, so `cargo test --test cli` selects it. No `[[test]]` entry is needed
   in `Cargo.toml` for this standard layout (you can add one to configure a
   target explicitly).

   This test invokes the compiled binary and verifies its JSON and error
   behavior. When Cargo builds an integration-test target, it also builds the
   package's binary target and provides its path as
   `CARGO_BIN_EXE_word-lab`. The `env!` macro embeds that path in the test at
   compile time, so `Command` runs the correct executable without hard-coding
   where Cargo put it. It is Cargo's choice to build the binary for the
   integration test—not the `env!` macro's use—that ensures the executable is
   available.
3. **Doc tests** are Rust code blocks in `///` API documentation. The example
   on `analyze` compiles and runs under `cargo test --doc`, helping keep the
   public example accurate. Ordinary Markdown lessons are not doc-tested.

Tests check observable behavior, not just happy paths. See empty input,
punctuation-only input, Unicode lowercase conversion, missing/extra CLI
arguments, and file errors. These do not imply that the simple analyzer handles
all Unicode word-boundary or case-folding rules.

## Formatting, linting and editor support

`cargo fmt` applies rustfmt; the `--check` form verifies formatting without
editing. Clippy suggests improvements beyond compiler warnings; investigate
the advice rather than applying every suggestion mechanically. The command
above makes warnings fail the run, useful as a CI check. rust-analyzer in the
devcontainer provides diagnostics, navigation, completion and refactoring.
Hover a type or symbol, go to its definition, and inspect inferred types.
`cargo doc --open` opens local generated API docs.

For runtime investigation, use `dbg!(&value)` temporarily (it prints file and
line information to stderr and returns the expression) or configure an
appropriate debugger for the environment. Avoid leaving diagnostic prints in
production paths. `RUST_BACKTRACE=1 cargo run -- ...` can help when a program
panics; it is not a substitute for handling a normal `Result` error.

## Exercises

1. Add a unit test for `"one, ONE two"` and assert total and per-word counts.
   Run it by name, then run all tests.
2. In `rejects_missing_and_extra_arguments`, trace what happens for `vec![]`.
   This passes **no command-line arguments** (it is not an empty input file).
   Run `cargo test --test cli rejects_missing_and_extra_arguments` and explain
   why the program prints its usage message and exits unsuccessfully.
3. Break the `analyze` doc example, run `cargo test --doc`, then restore it.
   Finish with formatting, Clippy and the full test suite above.

Next: [8. Concurrency and ecosystem](08-ecosystem.md).
