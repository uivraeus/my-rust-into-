# 8. Concurrency, ecosystem and next steps

Run `cargo run --example 06_concurrency` and read
[`06_concurrency.rs`](../examples/06_concurrency.rs). It runs three separate
demonstrations using only the standard library:

```text
sum from worker: 10
received: hello from worker
shared counter: 3000
```

**Concurrency** is about managing tasks whose execution can overlap;
**parallelism** is when tasks actually execute at the same time, for example
on separate CPU cores. Threads let the operating system schedule work
independently, but starting multiple threads does not guarantee parallel
execution or a particular order.

## 1. Spawn a thread and join it

The first function transfers a vector to a worker and gets its result back:

```rust
use std::thread;

let values: Vec<_> = (1..=4).collect();
let worker = thread::spawn(move || values.iter().sum::<i32>());
let sum = worker.join().expect("sum worker panicked");
assert_eq!(sum, 10);
```

- `thread::spawn(...)` starts a thread and returns a *join handle*. `|| ...`
  is a closure with no arguments. Its last expression is its return value.
- `move` makes the closure take ownership of the captured `values` vector.
  The original binding cannot be used after the spawn. The worker might outlive
  the function that spawned it, so a normal borrowed local is not generally
  suitable for `thread::spawn`.
- `join()` waits for the worker and returns `Result`: `Ok(sum)` on normal
  completion, or `Err(...)` if the worker panicked. The example uses `expect`
  to stop with a clear message on panic. In a real application, decide how to
  report or recover from a failed worker.

> **About `expect`:** Read `.expect("message")` as “give me the success value,
> otherwise panic with this message.” For a `Result`, it extracts `Ok(value)`
> or panics on `Err`; for an `Option`, it extracts `Some(value)` or panics on
> `None`. The message is shown when the expectation *fails*. `expect` does not
> catch panics itself: here, `join()` turns a worker panic into `Err`, and
> `expect` then panics in the calling thread.

The worker owns the vector; it doesn't need a mutex. Here `sum::<i32>()`
specifies the result type so Rust knows which type to sum into. A thread can
return a result through `join()`, but `join()` only gives it to you once the
thread finishes. For sending messages while work is in progress, use a channel.

## 2. Transfer a message through a channel

The second function creates a channel and moves its sender into a worker:

```rust
use std::{sync::mpsc, thread};

let (sender, receiver) = mpsc::channel();
let worker = thread::spawn(move || {
    sender.send(String::from("hello from worker"))
        .expect("receiver disconnected");
});
let message = receiver.recv().expect("sender disconnected");
worker.join().expect("message worker panicked");
assert_eq!(message, "hello from worker");
```

`mpsc` means *multiple producer, single consumer*: a sender can be cloned for
multiple producers, while the standard channel has one receiver. `send` moves
the `String` into the channel; after a successful send, the sender no longer
owns that value. `recv()` waits until it receives a message or the channel
disconnects because all senders have been dropped. `send` returns an error
if the receiver has been dropped; `recv` returns an error if no message is
available and all senders are gone. The example uses `expect` to make either
failure visible.

The channel carries the message; it does **not** wait for the worker to finish.
The separate `join()` ensures the worker has finished and reports a panic.
In a longer-lived producer, you might send multiple messages; receiving can
happen while the producer continues working.

## 3. Share mutable state with `Arc<Mutex<T>>`

The third function starts three workers, each incrementing one shared counter
1,000 times:

```rust
use std::{sync::{Arc, Mutex}, thread};

let counter = Arc::new(Mutex::new(0));
let mut workers = Vec::new();
for _ in 0..3 {
    let counter = Arc::clone(&counter);
    workers.push(thread::spawn(move || {
        for _ in 0..1_000 {
            let mut count = counter.lock().expect("counter mutex poisoned");
            *count += 1;
        }
    }));
}
for worker in workers {
    worker.join().expect("counter worker panicked");
}
let count = counter.lock().expect("counter mutex poisoned");
assert_eq!(*count, 3_000);
```

Read `Arc<Mutex<i32>>` from the inside out:

- `Mutex<i32>` protects the integer with a *mutex* (mutual-exclusion lock).
  `lock()` waits if necessary and returns a guard that grants access. Only one
  thread holds the lock at a time. `*count += 1` updates the protected integer
  through the guard.
- The guard releases the lock when it is dropped. In this example `count` goes
  out of scope at the end of each loop iteration, so the lock is not held
  while the worker starts the next iteration.
- `Arc` is an **atomically reference-counted** shared owner. `Arc::clone`
  creates another owner of the *same* mutex; it does not copy the counter.
  Each `move` closure gets its own `Arc` owner, while the original stays with
  the main thread. The data is dropped when its last `Arc` owner is dropped.

`lock()` returns a `Result`: a mutex can become *poisoned* if a thread panics
while holding it. `expect` makes that failure explicit rather than assuming
the protected state is sound. Joining all workers before reading the result
ensures the main thread sees the final count. Without those joins, locking
alone wouldn't guarantee that all increments had happened yet.

Choose the approach that fits: a channel transfers messages or ownership;
`Arc<Mutex<T>>` lets threads coordinate access to shared state. Locks can
cause contention or deadlock if used poorly, so keep locked sections small
and don't lock blindly. Rust prevents data races in safe code, but it doesn't
prevent all concurrency bugs.

### How does Rust check thread safety?

`Send` and `Sync` are marker traits the compiler uses to check thread-safety
constraints. Roughly, `Send` means ownership of a value can be transferred
between threads; `Sync` means shared references to it can be used across
threads. `Arc` supports shared ownership across threads, while `Mutex` controls
access to its contents. These checks do not prevent deadlocks, incorrect
ordering, or races in external systems such as files and databases.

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

1. In `thread_example`, change the worker to return both the sum and the number
   of items as a tuple. Destructure the result after `join()` and print both.
2. Try using `values` after spawning the `move` closure. Read the compiler
   error, then restore the example. Consider what would need to change to share
   data rather than transfer ownership.
3. Change the channel worker to send two messages and receive both before
   joining it. What happens if you try to use a sent `String` afterward?
4. Change the number of counter workers or increments and predict the final
   count before running. Why are the joins needed even though there is a mutex?
5. Extend the lab application with a clearly specified feature (for example,
   report the longest token). Add unit and CLI tests, then run fmt, Clippy and
   all tests. Explain your tokenization and tie-breaking rules.

For a deeper tour, continue with the [Book](https://doc.rust-lang.org/stable/book/)
and [Rust by Example](https://doc.rust-lang.org/stable/rust-by-example/).
You now have a map of the language and tooling; specialize as needed.
