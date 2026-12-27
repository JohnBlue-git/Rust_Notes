# docker/

The Rust + C/C++ toolchain image (plus libclang, for `ch06_ffi`'s `bindgen`) and the scripts that use it. The image holds only the toolchain — no repo source is baked in; everything below bind-mounts the repo into the container at run time.

## `verify.sh` — does the tutorial still work?

```
./docker/verify.sh
```

Builds the toolchain image (cached after the first run; only rebuilds if `Dockerfile` changes) and runs `cargo build --workspace && cargo test --workspace` against the whole repo. This is the single command that proves every tutorial crate still compiles and passes its tests.

## `run.sh` — work with any Rust code in the repo

```
./docker/run.sh                       run the playground crate (cargo run; supports its own Cargo.toml deps)
./docker/run.sh run  path/to/file.rs   compile & run that single standalone .rs file directly with rustc (std only, no deps)
./docker/run.sh test path/to/file.rs   run the tests in that file's module, inside whichever crate owns it
```

`test` walks up from the given file to find its owning crate (nearest `Cargo.toml`), derives the module path from the file's location under that crate's `src/`, and runs `cargo test <module>` scoped to just that module — e.g. `./docker/run.sh test tutorial/ch00_syntax_basics/src/control_flow.rs` runs only `control_flow`'s tests, not the whole crate's.

Both scripts run the container as your host UID/GID, so build artifacts never end up root-owned, and both print every command they run (with variables expanded) before executing it.

## `seccomp-allow-io-uring.json`

Both scripts pass `--security-opt seccomp=docker/seccomp-allow-io-uring.json`: Docker's own default seccomp profile with only `io_uring_setup`/`io_uring_enter`/`io_uring_register` added, needed for `ch05_networking`'s raw `io_uring` design (see that chapter's README). Nothing else about the sandbox is loosened. `io_uring` can still be unavailable on a given host regardless (disabled by kernel policy, CI, or a hardened sandbox) — that one example's test fails loudly in that case rather than skipping, same as every other example in this tutorial being proven, not just described.
