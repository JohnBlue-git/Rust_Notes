# Rust Onboarding Tutorial for C++ Engineers

Status: ready-for-agent

## Problem Statement

The organization expects to eventually need to move C++ codebases to Rust, but the engineers who will do that work don't know Rust today. There's no compact, C++-referenced resource that lets a C++ engineer look up "how do I do the thing I already know how to do in C++" — across basic syntax, build tooling, the standard library, concurrency, networking, and calling into existing C/C++ code — and no reliable way to know whether that resource's example code still actually works after the Rust toolchain moves on.

## Solution

A self-contained Rust tutorial, built as a Cargo workspace of topic crates. Each crate pairs a C++-to-Rust mapping-table README with runnable example code for that topic, so a C++ engineer gets both a quick lookup table and working code to run and modify. A Docker-based Rust toolchain image plus a single verify script let anyone build and test every example on demand — without installing Rust on their host machine, and without ever letting the tutorial's claims silently rot out of sync with the code.

## User Stories

1. As a C++ engineer, I want a table mapping C++ variable/type declarations to their Rust equivalents, so that I can quickly translate familiar syntax.
2. As a C++ engineer, I want a clear explanation of Rust's ownership/move/borrow model compared to C++ copy/reference/pointer semantics, so that I understand why the compiler rejects code that would compile fine in C++.
3. As a C++ engineer, I want to see how Rust's default immutability (`let` vs `let mut`) compares to C++'s default-mutable variables, so that I write idiomatic Rust from the start instead of fighting the compiler.
4. As a C++ engineer, I want a mapping of C++ operators (arithmetic, logical, bitwise, operator overloading) to Rust's operator traits, so that I know how to overload operators on my own types.
5. As a C++ engineer, I want a mapping of `std::cin`/`std::cout` to Rust's `println!`/`std::io::stdin`, so that I can do basic console I/O.
6. As a C++ engineer, I want a mapping of `<fstream>` file I/O to Rust's `std::fs`/`std::io::Read`/`Write`, so that I can read and write files.
7. As a C++ engineer, I want `if`/`else`, `switch`, and loop constructs mapped to Rust's `if`/`else`, `match`, and `loop`/`while`/`for`, so that I can write control flow.
8. As a C++ engineer, I want to understand how Rust's `match` differs from `switch` (exhaustiveness, pattern matching), so that I use it idiomatically instead of as a dumb switch replacement.
9. As a C++ engineer, I want a mapping of `enum`/`struct`/`class`/`namespace` to Rust's `enum`/`struct`+`impl`/`mod`, so that I know how to structure code.
10. As a C++ engineer, I want to understand that Rust has no class inheritance and relies on traits plus composition instead, so that I don't try to force an inheritance hierarchy where it doesn't fit.
11. As a C++ engineer, I want a mapping of free functions and lambdas to Rust's `fn` and closures (`Fn`/`FnMut`/`FnOnce`), so that I can write functions and pass callbacks.
12. As a C++ engineer, I want a mapping of C++ templates to Rust generics and trait bounds, so that I can write generic code.
13. As a C++ engineer, I want to understand that Rust trait bounds are checked at the generic function's definition (unlike C++ template SFINAE/duck typing checked at instantiation), so that compiler errors point me to the right place.
14. As a C++ engineer, I want a mapping of `try`/`catch`/exceptions to Rust's `Result`/`Option`/`panic!`, so that I know how to handle errors.
15. As a C++ engineer, I want the `?` operator explained as the ergonomic replacement for propagating an error up the call stack, so that I don't write verbose manual error-checking after every call.
16. As a C++ engineer, I want `anyhow` and `thiserror` introduced as the crates idiomatic real-world Rust code uses for error handling, so that I don't hand-write boilerplate `Error` trait implementations.
17. As a C++ engineer, I want to understand when `panic!`/`catch_unwind` is (and mostly isn't) the right tool, so that I don't misuse panics as a general exception-handling mechanism.
18. As a C++ engineer, I want to understand that Cargo replaces CMake/meson/make/pkg-config/vcpkg all at once, so that I stop looking for a separate build-system tool.
19. As a C++ engineer, I want a mapping of CMake's binary/library targets to Cargo's binary/library targets, so that I know how to structure a build for an executable versus a library.
20. As a C++ engineer, I want to understand how `Cargo.toml` dependencies replace manual linking and `find_package`/`target_link_libraries`, so that I can add a third-party library to my project.
21. As a C++ engineer, I want a mapping of CMake's PUBLIC/PRIVATE/INTERFACE link visibility to Rust's `pub`/`pub(crate)`/private module visibility, so that I understand how to control what a crate exposes.
22. As a C++ engineer, I want to understand Cargo workspaces as the equivalent of a CMake multi-subproject build, so that I can structure a large codebase into multiple crates.
23. As a C++ engineer, I want to understand Cargo features and build profiles (dev/release) as the equivalent of CMake build types and compile-time options, so that I can configure debug versus optimized builds.
24. As a C++ engineer, I want a mapping table from `std::vector`/`std::map`/`std::unordered_map`/`std::set`/`std::deque`/`std::string` to their Rust equivalents, so that I can pick the right container.
25. As a C++ engineer, I want a mapping table from common `<algorithm>` functions (`sort`, `find`, `transform`, `accumulate`, `for_each`) to their Rust equivalents, so that I can translate algorithm usage.
26. As a C++ engineer, I want an introduction to Rust's lazy iterator-chaining style (`.iter().filter().map().collect()`), so that I write idiomatic Rust instead of C-style index loops.
27. As a C++ engineer, I want to understand the difference between `.iter()`, `.into_iter()`, and `.iter_mut()`, so that I know whether iterating over a collection borrows it, consumes it, or mutably borrows it.
28. As a C++ engineer, I want a mapping table from `std::thread`, `std::mutex`, `std::atomic`, `std::condition_variable`, and `std::shared_mutex` to their Rust equivalents, so that I can write multithreaded code.
29. As a C++ engineer, I want to be told explicitly that Rust's standard library has no counting/binary semaphore equivalent, so that I don't waste time searching the standard library for one.
30. As a C++ engineer, I want a pointer to where to reach for a semaphore in async Rust code (`tokio::sync::Semaphore`), so that I know what to use if I need one later.
31. As a C++ engineer, I want to understand how Rust's ownership rules combine with `Arc`/`Mutex` to prevent data races at compile time, so that I understand why sharing state across threads looks different from C++.
32. As a C++ engineer, I want to see basic blocking socket I/O with `std::net`, so that I have a baseline before learning the async model.
33. As a C++ engineer, I want an introduction to `async`/`await` and the `tokio` runtime as the equivalent of `boost::asio`'s event loop, so that I can write non-blocking network code.
34. As a C++ engineer, I want it made explicit that `async`/`await` is a new paradigm without a direct pre-C++20 syntax analog, so that I don't expect a mechanical, line-by-line translation from `boost::asio`.
35. As a C++ engineer, I want a small worked example of a tokio-based TCP echo server, so that I can see the event-loop model in action rather than just read about it.
36. As a C++ engineer, I want to understand the raw `unsafe extern "C"` mechanism for calling C functions, so that I understand what's actually happening underneath any FFI tooling.
37. As a C++ engineer, I want to see `bindgen` used to auto-generate Rust bindings from a C header, so that I don't have to hand-transcribe function signatures.
38. As a C++ engineer, I want to see the `cxx` crate used to safely call a real C++ class (with methods and exceptions), so that I can interop with existing C++ code during a migration without writing brittle manual shims.
39. As a C++ engineer, I want to see how a C++ exception thrown across the FFI boundary is surfaced as a Rust `Result`, so that I can handle it idiomatically on the Rust side.
40. As a C++ engineer, I want each topic to be its own crate with its own README, so that I can jump directly to the topic I need instead of reading the whole tutorial linearly.
41. As a C++ engineer, I want a Docker-based toolchain image that doesn't require installing Rust on my host, so that I can build and try the examples without touching my system's existing C++ toolchain setup.
42. As a C++ engineer, I want the Docker image to contain only the toolchain and not the source code, so that I can edit examples locally and rebuild without rebuilding the image.
43. As a C++ engineer, I want a single verify command that builds and tests every example crate, so that I can trust the examples actually compile and behave as described before I rely on them.
44. As a maintainer of this tutorial, I want the verify command to fail loudly if any example stops compiling or passing its tests (e.g. after a Rust toolchain upgrade), so that the tutorial doesn't silently rot.

## Implementation Decisions

- **Repository layout**: a single Cargo workspace at the repo root containing seven topic crates, in this dependency order: `ch00_syntax_basics`, `ch01_oop_functional`, `ch02_build_and_packaging`, `ch03_stdlib_collections`, `ch04_concurrency`, `ch05_networking`, `ch06_ffi`. The `ch0N_` prefix (rather than a bare leading digit) is required because Cargo rejects package names that start with a digit.
- **Per-crate shape**: each crate has a `README.md` holding the C++→Rust mapping table and prose for that topic, plus example code under `src/` that is the actual thing being tested — the README should reference or embed that same code rather than hand-copy a second version of it, so there is only one place the example can drift out of date.
- **`ch00_syntax_basics`** covers: variables/types and default immutability, ownership/move/borrow ("copy or reference"), operators, console and file I/O, control flow (`if`/`else`, `match` for `switch`, loops), functions, generics, macros, lifetimes, and error handling: `Result`/`Option`/`?`/`panic!`/`catch_unwind` plus `anyhow` and `thiserror` for real-world use.
- **`ch01_oop_functional`** deepens the OOP and functional topics: structs and methods, traits and trait objects instead of inheritance, composition, closures, and iterator transformations.
- **`ch02_build_and_packaging`** covers Cargo only — no CMake/meson example is built. Content: binary vs. library targets, `Cargo.toml` dependency declarations, `pub`/`pub(crate)`/private visibility as the analog to CMake's PUBLIC/PRIVATE/INTERFACE link visibility, workspaces as the sub-project mechanism, and features/build profiles.
- **`ch03_stdlib_collections`** covers a direct container/algorithm mapping table plus a dedicated iterator-chaining subsection covering `.iter()` vs `.into_iter()` vs `.iter_mut()` (borrow vs. consume vs. mutable borrow).
- **`ch04_concurrency`** covers `std::thread`/`Mutex`/atomics/`Condvar`/`RwLock` with direct mappings, plus `Arc`+`Mutex` for shared ownership across threads. The mapping table documents that Rust's std has no semaphore equivalent; no semaphore is implemented or shipped as an example — only a one-line pointer to `tokio::sync::Semaphore` for async contexts. This chapter also introduces `async`/`await` as a second, different concurrency model (cooperative tasks on an executor, vs. OS threads), grounded against C++20 coroutines (`co_await`/`co_return`/`co_yield`) with a mapping table, plus two small, deliberately non-networking runnable examples: an ordinary `async fn` using `tokio::fs` (the sugared, `co_await`-equivalent layer) and a hand-rolled `Future` implementation exercising `poll`/`Waker` directly (the low-level layer C++ leaves entirely to a hand-written `promise_type`, whereas Rust ships the `Future` trait itself in `std`, letting a hand-rolled future and a runtime-provided one interoperate through the same interface). `ch05_networking` builds on this `Future`/`async` foundation for one specific purpose: socket event loops.
- **`ch05_networking`** covers socket programming with Rust as a comparison of *designs*, not just a syntax mapping: a brief blocking `std::net` baseline, then the same TCP echo server built four ways — (1) thread-per-connection (`std::net` + `std::thread`, blocking), (2) a manual, readiness-based event loop on `mio`, spread across one reactor per CPU core (a direct, hand-rolled analog to a C++ engineer picking `select`/`poll`/`epoll` themselves, including the resulting "thundering herd" wrinkle from multiple reactors racing to `accept()`), (3) `tokio` async/await (the `boost::asio` `epoll`-backend equivalent, explicitly flagged as a new paradigm rather than a mechanical syntax mapping), and (4) a raw `io_uring` event loop on the `io-uring` crate directly — Linux's completion-based alternative to (2) and (3)'s readiness-based model, and the equivalent of `boost::asio`'s `io_uring` backend (`BOOST_ASIO_HAS_IO_URING`). The README also states, in prose plus one mapping-table row (no separate runnable example needed): tokio's reactor is built on `mio`, which wraps the same OS-level readiness mechanisms `boost::asio` itself picks between per platform (`epoll` on Linux, `kqueue` on BSD/macOS, IOCP on Windows) — contrasted directly against design (2)'s manual approach, so the point that tokio is doing the same job automatically actually lands. Design (4) requires a custom Docker seccomp profile (`docker/seccomp-allow-io-uring.json`, the stock default plus only the `io_uring_*` syscalls) since Docker blocks them by default; it's documented as the one design in this tutorial not guaranteed to run on every host (`io_uring` is frequently restricted by kernel policy, CI runners, or hardened sandboxes), and its test fails loudly rather than skipping when unavailable, consistent with every other example being proven rather than just described.
- **`ch06_ffi`** covers the raw `unsafe extern "C"` mechanism first, then `bindgen` for calling into C libraries, then the `cxx` crate as the recommended safe path for calling real C++ classes/methods, including C++ exceptions surfaced as Rust `Result`s.
- **Docker**: one `Dockerfile` providing the Rust toolchain plus a C/C++ compiler (needed both for linking in general and for the FFI examples) and libclang (needed by `bindgen`). The image holds only the toolchain — no source is baked in; the workspace is bind-mounted into the container at build/verify time. `docker/verify.sh` and `docker/run.sh` also pass a custom seccomp profile (`docker/seccomp-allow-io-uring.json`: Docker's stock default profile plus only `io_uring_setup`/`io_uring_enter`/`io_uring_register` allowed), needed for `ch05_networking`'s raw `io_uring` design — nothing else about the sandbox is loosened.
- **Verify script**: a single `verify.sh` (or equivalent) that runs `cargo build --workspace && cargo test --workspace` inside the Docker container against the bind-mounted workspace. This is the one command that proves the tutorial's examples still work.
- **Issue tracking / repo scaffolding**: already set up via `/setup-matt-pocock-skills` — local-markdown issue tracker under `.scratch/`, default triage labels, single-context domain-doc layout (no `CONTEXT.md`/ADRs exist yet for this repo, so none apply here).

## Testing Decisions

- A good test here asserts external, observable behavior of an example — e.g. "the counter equals N after M threads increment it," "the echo server returns the bytes a client sent," "the call into the linked C/C++ function returns the expected value" — not the internal structure of the demo code.
- The single testing seam is the Docker-driven `cargo test --workspace` run (which builds the whole workspace first). Every topic crate is exercised through that one seam:
  - `ch04_concurrency`, `ch05_networking`, and `ch06_ffi` carry meaningful `#[test]` functions asserting runtime behavior (thread synchronization results, echo server round-trip, FFI call results).
  - `ch03_stdlib_collections` carries `#[test]` functions asserting iterator-chain results (e.g. a `filter`/`map`/`fold` chain produces the expected value).
  - `ch00_syntax_basics` is primarily proven by successful compilation and focused tests; `ch01_oop_functional` includes runtime tests for trait dispatch, composition, closure captures, and iterator results.
- No separate seam is added to check that README prose matches the compiled code — the design decision above (README references/embeds the tested source rather than duplicating it) is what keeps that in sync, rather than a second verification pass.
- Prior art: none internal — this is a new, empty repository. The pattern to follow is the standard Rust convention of colocated `#[cfg(test)] mod tests` blocks per crate, not a separate external test framework.

## Out of Scope

- A full CMake/meson mixed-build example linking Rust into a C++ build (Cargo-only, per the build-and-packaging decision).
- A hand-rolled semaphore implementation or example.
- Exhaustive coverage of every C++ standard-library container/algorithm — only the commonly used ones listed above.
- Coverage of unstable/nightly-only Rust features.
- Performance benchmarking or profiling tooling.
- GUI/desktop application frameworks.
- Cross-compilation or packaging of the resulting Rust binaries for a specific deployment target (e.g. an embedded/BMC platform). This may be worth its own future spec given the organization's context, but is not part of this tutorial.
- A production-grade `io_uring` server: no `SO_REUSEPORT`/`EPOLLEXCLUSIVE`-equivalent handling of the raw `io_uring` design's single ring (unlike design (2), it isn't extended to one ring per CPU core), no registered buffers/files, no `io_uring`-specific accept/read/write batching optimizations. `ch05_networking`'s `io_uring_event_loop.rs` demonstrates the completion-based model itself, not how to make it fast. Tokio's own default reactor still does not use `io_uring` at all (see `ch05_networking`'s README) — that remains a separate, still-evolving corner of the ecosystem (`tokio-uring`, `monoio`, `glommio`). Worth its own future spec if a workload's throughput needs ever justify going further than this chapter does.

## Further Notes

- Motivating context: the organization anticipates a future need to move C++ code to Rust and currently lacks the Rust proficiency to do that work; this tutorial is meant to close that gap for C++ engineers specifically, using their existing vocabulary as the on-ramp.
- Suggested build order mirrors the crate numbering (`ch00` → `ch06`), since later topics depend on concepts introduced earlier (ownership before OOP/functional patterns, concurrency before async, async before the networking event loop). Setting up the Docker image and `verify.sh` early is worth doing before or alongside `ch00`, so every crate added afterward is verified as it lands rather than at the end.
- This repository (`Rust_Notes`) was empty before this effort; `/setup-matt-pocock-skills` has already scaffolded `CLAUDE.md` and `.claude/agents/*` for the local-markdown issue tracker, default triage labels, and single-context domain docs. Git has not yet been initialized — that's an implementation-time step, not part of this spec.
