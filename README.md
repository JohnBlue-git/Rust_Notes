# Rust for C++ Engineers

A compact, runnable Rust tutorial that uses the C++ you already know as the
starting point. Each chapter maps C++ concepts to their Rust equivalents,
and every example is real code that gets compiled and tested. If this
README or a chapter describes something, a test proves it works.

You don't need Rust installed. Everything runs inside a Docker container
through two scripts.

## Quick start

Requirements: Docker on Linux, usable without `sudo`, plus network access
(crates are downloaded from crates.io).

```
./docker/verify.sh     # build and test every chapter
./docker/run.sh        # run the scratch playground crate
```

The first run takes a few minutes, because it builds the toolchain image
and compiles every dependency. Later runs reuse both.

## Chapters

Read them in order. Later chapters assume earlier ones (ownership before
concurrency, concurrency before async, async before networking).

| Chapter | What it covers |
|---|---|
| [`ch00_syntax_basics`](tutorial/ch00_syntax_basics/README.md) | Variables and default immutability, ownership and borrowing, lifetimes, `const`/`static`, operators, console and file I/O, control flow, functions, generics, macros, and error handling. |
| [`ch01_oop_functional`](tutorial/ch01_oop_functional/README.md) | Rust's struct/trait/composition approach to OOP, plus closures, iterators, and functional transformations, compared with C++. |
| [`ch02_build_and_packaging`](tutorial/ch02_build_and_packaging/README.md) | Cargo compared with CMake and Meson: binary and library targets, dependencies, `pub` visibility vs. `PUBLIC`/`PRIVATE`, workspaces as sub-projects, features and build profiles. |
| [`ch03_stdlib_collections`](tutorial/ch03_stdlib_collections/README.md) | STL containers and `<algorithm>` mapped to Rust collections, iterator chains, and `.iter()` vs. `.into_iter()` vs. `.iter_mut()`. |
| [`ch04_concurrency`](tutorial/ch04_concurrency/README.md) | `std::thread`, `Mutex`, atomics, `Condvar`, `RwLock`, and `Arc`, then `async`/`.await` compared with C++20 coroutines. |
| [`ch05_networking`](tutorial/ch05_networking/README.md) | One TCP echo server built four ways: thread-per-connection, a hand-written `epoll`-style event loop (`mio`), `tokio` (the `boost::asio` equivalent), and raw `io_uring`. |
| [`ch06_ffi`](tutorial/ch06_ffi/README.md) | Calling C (`unsafe extern "C"`, `cc`, `bindgen`) and C++ (`cxx`, with C++ exceptions surfacing as `Result`). |

## How to read a chapter

1. **Start with the chapter's `README.md`.** Most sections have a mapping
   table with `C++ | Rust | Note` columns, plus prose for the parts that
   don't map one-to-one.
2. **Follow the link to the source file.** Each topic is one small file
   under `src/` with a doc comment at the top explaining it. READMEs link
   to the code rather than copying it, so the code you're reading is
   exactly the code that gets tested.
3. **Read the tests at the bottom of the file** (`#[cfg(test)] mod tests`).
   They show what the example actually does.
4. **Look for `compile_fail` examples** in doc comments (ch00–ch04). These
   are snippets Rust *rejects*, such as using a value after it's been moved,
   or sharing an `Rc` across threads. The test passes only if the snippet
   fails to compile, which is how the tutorial proves a mistake is caught
   at compile time rather than just claiming it.
5. **Run it, change it, and run it again** with `./docker/run.sh test`
   (below). For your own experiments, use [`playground/`](playground/README.md).

## Running things

All commands run from the repo root.

| Command | What it does |
|---|---|
| `./docker/verify.sh` | Builds and tests every chapter (`cargo build --workspace && cargo test --workspace`). This is the one command that proves the whole tutorial works. |
| `./docker/run.sh test tutorial/ch00_syntax_basics/src/ownership.rs` | Runs only that file's unit tests, inside the crate that owns it. |
| `./docker/run.sh test tutorial/ch00_syntax_basics/src/lib.rs` | Runs every test in that one chapter, including its `compile_fail` doctests. Pointing at a crate's `lib.rs` (or any file outside `src/`) selects the whole crate. |
| `./docker/run.sh` | Runs the [`playground`](playground/README.md) crate (`cargo run`). Edit `playground/src/main.rs`, then run it again. It can use any dependencies you add to its own `Cargo.toml`. |
| `./docker/run.sh run path/to/file.rs` | Compiles and runs one standalone `.rs` file that has a `fn main`, using `rustc` directly (standard library only, no dependencies). The file must be inside the repo. |

`run.sh test <file>` filters by module name, and Cargo skips doctests when
given a filter. So to see a file's `compile_fail` examples run, test the
whole chapter through its `lib.rs`, or use `./docker/verify.sh`.

The playground is deliberately *not* part of the workspace, so nothing you
do there can break `verify.sh`.

### What the scripts do

- **The image holds only the toolchain**: Rust 1.98.1, a C/C++ compiler,
  and libclang (for `ch06_ffi`'s `bindgen`). See
  [`docker/Dockerfile`](docker/Dockerfile). The repo is bind-mounted into
  the container at `/workspace` on every run, so your edits are picked up
  immediately without rebuilding anything.
- **Build output stays on your machine**, in `target/` (git-ignored), so
  repeated runs only recompile what changed. Downloaded crates don't
  persist, though: they live inside the container, which is removed after
  each run, so every run fetches them again.
- **Commands run as your own user ID and group ID**, so nothing in
  `target/` ends up owned by root.
- **`run.sh` prints every command it runs** before running it, with
  variables expanded, so you can copy the exact `docker run` line.
- **A custom seccomp profile** (Docker's default, plus three `io_uring`
  system calls) is passed on every run. `ch05_networking`'s `io_uring`
  example needs it. See [`docker/README.md`](docker/README.md).

## Repository layout

```
.
├── tutorial/
│   ├── ch00_syntax_basics/     each chapter crate has:
│   ├── ch01_oop_functional/      README.md   C++ -> Rust OOP/functional mapping
│   ├── ...                       src/        tested example code
│   └── ch06_ffi/
|
├── Cargo.toml              workspace: lists every chapter crate
├── playground/             scratch crate, outside the workspace
├── docker/
│   ├── Dockerfile          toolchain image
│   ├── verify.sh           build + test everything
│   ├── run.sh              run or test one thing
│   └── seccomp-allow-io-uring.json
|
└── .scratch/rust-onboarding-tutorial/
    ├── spec.md             design spec for the tutorial
    └── issues/             one ticket per chapter (with implementation notes)
```

A few chapters have extra directories:

- `tutorial/ch02_build_and_packaging/independent_workspace/` is a nested workspace
  example.
- `tutorial/ch06_ffi/c/` and `tutorial/ch06_ffi/cpp/` hold the C and C++ sources that
  `build.rs` compiles.

## Troubleshooting

| Symptom | Cause and fix |
|---|---|
| `permission denied while trying to connect to the Docker daemon socket` | Your user can't run Docker without `sudo`. Add yourself to the `docker` group (`sudo usermod -aG docker $USER`), then log out and back in. |
| `cannot attach stdin to a TTY-enabled container because stdin is not a terminal` | `run.sh` needs an interactive terminal. In CI or other scripts, use `verify.sh`, which doesn't. |
| `error: ... is outside the repo ... it must be reachable through the bind mount` | `run.sh` can only see files inside this repo. Move the file into it (for example, into `playground/`). |
| `ch05_networking`'s `io_uring` tests fail with `failed to create an io_uring instance ... Operation not permitted`, plus a connection-reset or connection-refused error from the test client | The container is missing this repo's seccomp profile (the scripts always pass it, but a hand-written `docker run` won't), or the host itself blocks `io_uring` (kernel policy, a hardened sandbox, some CI runners). This is the one example not guaranteed to run everywhere. See [`ch05_networking/README.md`](tutorial/ch05_networking/README.md). |
