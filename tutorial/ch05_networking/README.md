# ch05 — Networking

Socket programming with Rust, shown as a comparison of *designs* for the
same problem — a TCP echo server — rather than a single syntax mapping.
Each design makes a different tradeoff a C++ engineer already recognizes
from `std::net`/raw sockets, `select`/`poll`/`epoll`, or `boost::asio`.

`async`/`.await` fundamentals (grounded against C++20 coroutines) already
live in [`ch04_concurrency`'s README](../ch04_concurrency/README.md), in
its "Cooperative concurrency" section — this chapter builds on that foundation
for one specific purpose: socket event loops. It doesn't re-explain
`async`/`.await` itself.

## The four designs

All four solve the identical problem — echo back whatever bytes a
client sends — proven the same way in every case: a test client connects,
sends a message, half-closes its write side, and asserts the bytes it
reads back match. See [`src/test_support.rs`](src/test_support.rs) for
that shared assertion helper.

| Design | Module | C++ analog | Note |
|---|---|---|---|
| Thread-per-connection | [`src/thread_per_connection.rs`](src/thread_per_connection.rs) | a blocking `accept()` loop spawning a `std::thread` per client | Also this chapter's blocking `std::net` baseline. Simplest to reason about; doesn't scale past a modest connection count — one OS thread per open connection is real overhead. |
| Manual event loop | [`src/manual_event_loop.rs`](src/manual_event_loop.rs) | hand-picking `select`/`poll`/`epoll` yourself, spread across a thread pool | Built directly on [`mio`](https://docs.rs/mio) — the exact crate `tokio`'s own reactor uses. Runs one independent reactor per CPU core, each with arbitrarily many connections, at the cost of hand-writing the readiness-driven state machine (see below). |
| Async event loop | [`src/tokio_event_loop.rs`](src/tokio_event_loop.rs) | `boost::asio` (`io_context` + coroutines/`co_spawn`), `epoll` backend | Same job as the manual event loop — arbitrarily many connections spread across worker threads (`tokio`'s default runtime also uses one worker per CPU core) — but `tokio` does the `mio`/epoll bookkeeping *and* the work distribution for you. Explicitly a new paradigm, not a mechanical syntax mapping onto either of the other two designs. |
| Raw `io_uring` event loop | [`src/io_uring_event_loop.rs`](src/io_uring_event_loop.rs) | `boost::asio`'s `io_uring` backend (`BOOST_ASIO_HAS_IO_URING`) | **Completion-based**, not readiness-based — see below. Built directly on the [`io-uring`](https://docs.rs/io-uring) crate, one layer below `tokio-uring`/`monoio`/`glommio`. Requires this repo's custom seccomp profile (see below) and isn't guaranteed to run on every host. |

Reading `manual_event_loop.rs` next to `tokio_event_loop.rs` is the point: the manual version's `HashMap<Token, TcpStream>`, its `WouldBlock`-driven read loops, its explicit `poll.poll(&mut events, None)` call, and its one-reactor-per-core thread spawning are exactly what `tokio::spawn` + `.await` are doing for you in the async version — just made visible instead of hidden inside the runtime.

## Inter-process communication (IPC)

The TCP examples above can communicate across process boundaries, but TCP
isn't the only IPC mechanism. **IPC** means communication between distinct
processes; Rust channels and shared-memory concurrency primitives in
[`ch04_concurrency`](../ch04_concurrency/README.md) coordinate threads/tasks
within one process and are not IPC by themselves.

Common choices include:

| Mechanism | Rust standard-library entry point | Typical use |
|---|---|---|
| Child-process pipes | `std::process::Command`, `Stdio::piped`, `Child::stdin`/`stdout` | Parent/child streams |
| Unix domain sockets | `std::os::unix::net::{UnixListener, UnixStream}` | Local bidirectional client/server communication |
| TCP loopback | `std::net::{TcpListener, TcpStream}` | Local IPC using a network protocol |
| Named pipes/FIFOs | Platform-specific APIs or a crate | Local streams with OS-specific semantics |
| Shared memory | Platform-specific mapping plus synchronization | Large shared data where copying is undesirable |

This chapter now includes a small, tested Unix-domain socket echo example in
[`src/ipc.rs`](src/ipc.rs). It follows the same half-close pattern as the TCP
tests, but uses a filesystem socket path and never opens a network port.
Unix-domain sockets are platform-specific; the module is compiled only on
Unix. For a parent/child exchange, `Command` can pipe the child's standard
input and output. Named pipes and shared memory require platform-specific
choices and synchronization, so they are not implemented in this chapter.

For a finite parent/child exchange, the standard-library shape is:

```rust
use std::io::Write;
use std::process::{Command, Stdio};

let mut child = Command::new("worker")
    .stdin(Stdio::piped())
    .stdout(Stdio::piped())
    .spawn()?;
child.stdin.take().unwrap().write_all(b"request\n")?;
let output = child.wait_with_output()?;
```

In production code, handle the absent pipe handles and child exit status
explicitly. When streaming, close the child's stdin to signal end-of-input
and drain stdout/stderr so a full pipe cannot block the child.

## Why the manual event loop looks like that

`mio`'s `Poll`/`Events`/`Token` API is a thin, portable wrapper directly over `epoll_ctl`/`epoll_wait` on Linux (`kqueue` on BSD/macOS, IOCP on Windows) — the same OS-level readiness mechanism a C++ engineer reaches for directly, and the same one `boost::asio` itself picks between per platform. Registering the listener and each accepted connection with `Interest::READABLE`, then looping on `poll.poll(...)` and dispatching by `Token`, *is* what "hand-picking epoll" looks like in Rust. `tokio`'s reactor is built on this exact crate — the manual design above is what that reactor is doing on your behalf, one layer down.

Within a single reactor, dispatch is still entirely serial — one `poll.poll()` call returns a batch of ready events, and they're handled one at a time, on that reactor's one thread, before the next `poll.poll()` call. `manual_event_loop.rs` gets genuine parallelism the same way `tokio`'s own default multi-threaded runtime does: not by making one loop concurrent internally, but by running **several independent reactors**, one per CPU core (`std::thread::available_parallelism()`), each accepting from its own clone of the same listening socket. That introduces a well-known wrinkle: when a connection arrives, more than one reactor's `poll.poll()` can wake for it, but only one of them actually wins the race to `accept()` it — every other reactor just sees an ordinary `WouldBlock`. This is the **"thundering herd"** problem; `SO_REUSEPORT` (or Linux's `EPOLLEXCLUSIVE` flag) exist specifically to avoid waking every waiter for one connection, and aren't used here, to keep this example to what safe `mio` alone exposes.

`io_uring` is a different, **completion-based** (not readiness-based) I/O model — instead of "tell me when this is ready, then I'll read it," you submit "read into this buffer" up front and get notified when it's *done*. `boost::asio` on Linux can sit on either model: it uses `epoll` by default, and since Boost 1.78 it also ships an `io_uring` backend (linked against `liburing`). Defining `BOOST_ASIO_HAS_IO_URING` alone enables that backend only for objects that need it, such as files, while sockets stay on `epoll`. Defining `BOOST_ASIO_DISABLE_EPOLL` as well moves every I/O object, sockets and timers included, onto `io_uring`. The choice is made at compile time, and your `async_read`/`co_await` code doesn't change.

Tokio's default reactor does not use `io_uring`. [`src/tokio_event_loop.rs`](src/tokio_event_loop.rs) is **epoll-style (readiness-based)**: `tokio::net::TcpListener`/`TcpStream` are registered with `mio`, which calls `epoll_wait`, and each `.await` on a read or accept resumes once the socket reports *ready*. Only then does tokio issue the actual non-blocking `read`/`accept`, the same `WouldBlock`-driven cycle `manual_event_loop.rs` writes out by hand. Tokio does have an `io-uring` feature, but it's Linux-only, requires `--cfg tokio_unstable`, targets `tokio::fs` file operations rather than `tokio::net` sockets, and isn't enabled in this crate's `Cargo.toml` anyway. Completion-based networking in Rust currently lives in separate runtimes (`tokio-uring`, `monoio`, `glommio`) or the raw `io-uring` crate — which [`src/io_uring_event_loop.rs`](src/io_uring_event_loop.rs) uses directly, one layer below any of those runtimes.

## The raw `io_uring` design, and why it needs `unsafe`

Every other design in this chapter registers *interest* ("tell me when this fd is readable") and still has to make the actual syscall itself once notified. `io_uring` inverts that: you submit the real operation up front — "read into this exact buffer" — and the kernel performs it and reports completion later. That shape is why `io_uring_event_loop.rs` needs `unsafe` in a way `manual_event_loop.rs` doesn't: the buffer you hand the kernel must stay at a fixed address and not be dropped until its completion actually arrives, since the kernel may read or write it at any point in between. The module keeps this sound by only ever handing out `Box`-allocated buffers (moving a `Box` moves the pointer, never the heap allocation it points to) and only dropping a connection's buffers once a completion confirms no operation is still targeting them.

**This design has a real portability cost the other three don't.** Docker's own default seccomp profile blocks the `io_uring_setup`/`io_uring_enter`/`io_uring_register` syscalls outright — a direct consequence of `io_uring`'s history of kernel security vulnerabilities, which has led plenty of container runtimes, CI providers, and hardened kernels to disable or restrict it entirely. This repo's [`docker/verify.sh`](../docker/verify.sh) and [`docker/run.sh`](../docker/run.sh) pass `--security-opt seccomp=docker/seccomp-allow-io-uring.json`, a copy of Docker's default profile with exactly those three syscalls added — nothing else about the sandbox is loosened. Even with that fix here, running this example somewhere else (a different CI runner, a locked-down cloud sandbox, a kernel with `io_uring` administratively disabled) can still fail outright, which is why `io_uring_event_loop.rs` doesn't try to detect that and skip gracefully — it fails loudly instead, consistent with every other example in this tutorial being proven, not just described.
