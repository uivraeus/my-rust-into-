# 8. Concurrency, ecosystem and next steps

Run `cargo run --example 06_concurrency` and read
[`06_concurrency.rs`](../examples/06_concurrency.rs). The vector moves into a
worker thread; `join()` waits for it and propagates a thread panic as an error.
Ownership makes it explicit why the main thread cannot also use the moved
vector. For shared mutable state, standard choices include `Arc<Mutex<T>>`
and channels; understand the synchronization and contention rather than
wrapping everything in a mutex.

`Send` and `Sync` are marker traits used to enforce thread-safety constraints:
roughly, `Send` permits transferring a value between threads, and `Sync`
permits sharing references between threads. They do not prevent every logic
error, deadlock, or race in external systems.

## Async is a different tool

An `async fn` produces a future; it doesn't run to completion just because it
was called. `.await` cooperatively waits for another future within an async
context. Rust's standard library defines futures and core primitives but does
not provide a general-purpose async runtime. Applications commonly choose a
runtime such as [Tokio](https://tokio.rs/), with compatible libraries.
Async is useful for many concurrent I/O operations; it is not automatic
parallelism, and blocking work on an async executor can stall other tasks.
Threads and synchronous code remain good choices when appropriate. Runtime
selection and deployment are beyond this introductory lab.

## Reading the ecosystem

| Need | Starting point |
|---|---|
| Standard types, I/O, threads | [std documentation](https://doc.rust-lang.org/stable/std/) |
| Find external crates | [crates.io](https://crates.io/) and [docs.rs](https://docs.rs/) |
| Serialization | [Serde](https://serde.rs/) and `serde_json`, used here |
| Command-line parsing | [clap](https://docs.rs/clap/); useful when manual argument parsing becomes unwieldy |
| Async I/O | [Tokio](https://tokio.rs/) and its ecosystem; choose libraries compatible with your runtime |
| Testing and API documentation | [Rust Book: tests](https://doc.rust-lang.org/stable/book/ch11-00-testing.html), [rustdoc book](https://doc.rust-lang.org/rustdoc/) |
| Rust versions and editions | [Rust releases](https://releases.rs/), [edition guide](https://doc.rust-lang.org/edition-guide/) |

These are examples, not mandatory dependencies. Evaluate a crate's API,
documentation, license, maintenance, release history, dependency tree,
minimum supported Rust version and security practices. Prefer standard-library
solutions when they meet the need. For version-specific claims, check the
official docs for the toolchain actually used.

Common conventions: `snake_case` for variables/functions/modules,
`UpperCamelCase` for types and traits, `SCREAMING_SNAKE_CASE` for constants;
format with rustfmt. Libraries generally expose useful structured errors and
avoid surprising panics; applications decide how to present errors. Rust API
documentation uses `///` and runnable examples. See the
[Rust API Guidelines](https://rust-lang.github.io/api-guidelines/).

## Exercises

1. Change the worker to return both the sum and the number of items as a tuple.
   Destructure the result after `join()` and print both.
2. Try using `values` after spawning the `move` closure. Read the compiler
   error, then restore the example. Consider what would need to change to share
   data rather than transfer ownership.
3. Extend the lab application with a clearly specified feature (for example,
   report the longest token). Add unit and CLI tests, then run fmt, Clippy and
   all tests. Explain your tokenization and tie-breaking rules.

For a deeper tour, continue with the [Book](https://doc.rust-lang.org/stable/book/)
and [Rust by Example](https://doc.rust-lang.org/stable/rust-by-example/).
You now have a map of the language and tooling; specialize as needed.
