# ch04 — Concurrency

`std::thread`/`mutex`/`atomic`/`condition_variable`/`shared_mutex`, mapped
against their Rust equivalents. Each section below has a runnable, tested
example in `src/` — this README points to it rather than repeating the code.

## Mapping table

| C++ | Rust | Note |
|---|---|---|
| `std::thread` | `std::thread::spawn` | See [`src/thread_and_mutex.rs`](src/thread_and_mutex.rs). |
| `std::mutex` | `Mutex<T>` | The mutex *owns* the data it protects (`Mutex<usize>`, not a mutex sitting next to a `usize`) — the only way to reach the value is through `.lock()`, so there's no separate variable to forget to lock. See [`src/thread_and_mutex.rs`](src/thread_and_mutex.rs). |
| `std::atomic<T>` | `AtomicUsize`, `AtomicBool`, `AtomicI32`, ... | One dedicated type per width/kind rather than a single template; same explicit `Ordering` (`memory_order`) argument on every op. See [`src/atomic.rs`](src/atomic.rs). |
| `std::condition_variable` | `Condvar` | Always paired with a `Mutex`; `.wait()` takes the guard and hands back a re-locked one when woken, like `wait(lock, pred)` re-locking before returning. See [`src/condvar.rs`](src/condvar.rs). |
| `std::shared_mutex` | `RwLock<T>` | `.read()` for a shared borrow (multiple readers at once), `.write()` for exclusive access — the same split as `lock_shared()`/`lock()`. See [`src/rwlock.rs`](src/rwlock.rs). |
| `std::shared_ptr` (for sharing something across threads) | `Arc<T>` | Needed to share ownership of a `Mutex`/`RwLock`/atomic across the threads that use it — see the note below. |

## Ownership + `Arc` prevent data races at compile time

Sharing a `Mutex` (or `RwLock`, or atomic) across threads needs `Arc<T>`,
not Rust's cheaper single-threaded shared-ownership type `Rc<T>`. This
isn't just a style preference: `Rc<T>` doesn't implement `Send`, so the
compiler rejects moving one into `thread::spawn` outright. A C++ engineer
moving a raw `shared_ptr` (or a `T*`) into a `std::thread` and racing it
gets a runtime data race, maybe; the Rust equivalent with `Rc` **doesn't
compile at all** — proved directly by a `compile_fail` doctest on
[`thread_and_mutex::increment_counter_with_threads`](src/thread_and_mutex.rs),
not just asserted in prose.

## No semaphore in `std`

Rust's standard library has **no counting or binary semaphore
equivalent** — don't go looking for one. For async code that needs one,
reach for [`tokio::sync::Semaphore`](https://docs.rs/tokio/latest/tokio/sync/struct.Semaphore.html)
(`tokio` is introduced below). No semaphore example is implemented in
this crate.

## Cooperative concurrency: `async`/`.await` vs. C++20 coroutines

Everything above is OS-thread-based concurrency — several threads, each
making forward progress independently, coordinated with `Mutex`/`Condvar`/
etc. `async`/`.await` is a second, different concurrency model: many
suspendable *tasks* cooperatively sharing threads via an executor
(`tokio`, here), closer to C++20 coroutines than to `std::thread`. It's
grouped into this same chapter because it's still fundamentally about
*concurrency* — just a different model — before `ch05_networking` uses it
for one specific purpose (socket event loops).

| C++20 (coroutines) | Rust | Note |
|---|---|---|
| `co_await expr` | `expr.await` | Same "suspend until ready, resume with a value" semantics. Rust's is postfix (`.await`), not a prefix keyword. Both compile to a state machine under the hood. |
| `co_return expr;` | plain `return expr;` (or a trailing expression) inside an `async fn` | No separate keyword needed — the compiler already knows the function is async from its `async fn` signature. Reaching the end implicitly returns `()`, same as any other fn. |
| `co_yield expr` (generator-style: suspend *and* produce a value each step) | no stable equivalent | A real gap, not just a naming difference — stable Rust has no compiler-driven generator. The sync case is a hand-written `Iterator` impl; the async case needs a crate (`async-stream`) to fake it with a macro. |
| a hand-rolled `promise_type` (`initial_suspend`/`final_suspend`/`return_value`/`get_return_object`/`unhandled_exception`) — the standard gives you only the language hook, no default shape at all | the `Future` trait, already defined in `std` (`poll(self: Pin<&mut Self>, cx: &mut Context) -> Poll<T>`) | See [`src/manual_future.rs`](src/manual_future.rs). C++20 ships only the compiler transform — every library (cppcoro, asio, your own code) invents its own coroutine return type. Rust ships one common trait every executor (tokio, async-std, smol) agrees on, so a hand-rolled future and a runtime-provided one are both just `Future`s — interchangeable, `.await`-able the same way. |
| calling a coroutine function alone doesn't start any work — something has to drive it (`io_context::run()`, or asio's `co_spawn`) | calling an `async fn` alone does nothing either — it just builds a `Future` value; an executor (`#[tokio::main]`, `#[tokio::test]`, `Runtime::block_on`) has to poll it to make anything happen | Same laziness trap on both sides. |

### The sugared layer: an ordinary `async fn`

See [`src/file_io.rs`](src/file_io.rs) — `write_then_read_back` uses
`tokio::fs::write(...).await` and `tokio::fs::read_to_string(...).await`,
no different in shape from a synchronous function except for the
`async`/`.await` keywords. This is the direct analog of a C++20 coroutine
using `co_await` on a file operation: ordinary control flow, just
suspend-and-resume points instead of a fully synchronous call.
Deliberately a file operation, not a network one — sockets are
`ch05_networking`'s focus, not this chapter's.

### The low-level layer: hand-rolling a `Future`

See [`src/manual_future.rs`](src/manual_future.rs) — `PollNTimes`
implements `Future` directly instead of using `async fn` sugar, the same
level C++20 leaves you at with a hand-written `promise_type`. Its `poll`
method returns `Poll::Pending` some number of times before `Poll::Ready`,
and — the detail worth internalizing — it calls
`cx.waker().wake_by_ref()` every time it returns `Pending`. An executor
doesn't busy-spin waiting for a future to become ready; it goes to sleep
until woken, so a future that returns `Pending` without ever waking
anything would hang its task forever. That wake-up handshake is exactly
what C++'s awaiter (`await_suspend`/`await_resume`) does — here it's an
explicit, visible step instead of something hidden behind a
compiler-generated coroutine frame.

`PollNTimes` satisfies that contract the simplest possible way: it wakes
itself immediately, every time — a deliberate busy-poll, not a model of
how a real I/O or timer future behaves. A real one stashes the `Waker`
somewhere (a timer wheel, an epoll registration, ...) and calls `.wake()`
later, from whatever background code detects the actual event; only then
does an executor's "asleep until woken" behavior actually save any work.
