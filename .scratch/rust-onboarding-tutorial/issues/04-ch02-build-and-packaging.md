# 04 — ch02_build_and_packaging

**What to build:** The build-tooling topic crate — Cargo covered as the sole build system, mapped against the CMake/meson concepts a C++ engineer already knows.

**Blocked by:** 01

**Status:** ready-for-agent

- [x] `ch02_build_and_packaging` crate added to the workspace members
- [x] README covers: Cargo binary vs. library targets, `Cargo.toml` dependency declarations (replacing `find_package`/`target_link_libraries`), `pub`/`pub(crate)`/private visibility mapped against CMake's PUBLIC/PRIVATE/INTERFACE link visibility, workspaces as the sub-project mechanism, and features/build profiles as the analog to CMake build types
- [x] A small nested example workspace (distinct from the top-level tutorial workspace) demonstrates the sub-project/workspace concept concretely
- [x] `cargo test --workspace` passes with this crate included

## Comments

Implemented as: `features.rs` (a real `Cargo.toml` `[features]` flag, enabled by default so plain `cargo test` exercises it), `visibility.rs` (`pub`/`pub(crate)`/private demonstrated via 3 doctests — a passing one proving `pub` is externally reachable, two `compile_fail` ones proving `pub(crate)` and private are not, since only a doctest is compiled as genuinely external code, unlike an in-crate `#[test]`), `src/bin/example_cli.rs` (an extra binary target alongside the library), and `nested_workspace_example/` (its own `engine`+`app` workspace, kept out of the top-level workspace on purpose, proven by a subprocess test in this crate's own `lib.rs` that shells out to `cargo test` inside it — so it's still covered by the single `cargo test --workspace` seam).

Two real discoveries along the way: (1) a workspace member's own `[profile.release]` table is silently ignored with a warning — profiles are workspace-wide, so it moved to the root `Cargo.toml` (documented in the README's profiles row); (2) the `pub(crate)` field triggers `dead_code` on a plain (non-test) build since only tests/doctests read it — fixed with `#[allow(dead_code)]`, same pattern as `ch01`'s `unused_macros` fix.

8 tests owned by this crate (5 unit, including the nested-workspace subprocess test, + 3 doctests); that subprocess test's own `cargo test` invocation additionally runs the nested workspace's 2 tests (engine + app), also verified passing standalone. `cargo build --workspace` is warning-free; `./verify.sh` green.

Code review (Standards + Spec axes): Standards found the nested `cargo test` subprocess didn't scrub `CARGO_TARGET_DIR`, risking inheriting a redirected target dir from the outer environment — fixed with `.env_remove("CARGO_TARGET_DIR")`. Spec found "dependency declarations" only pointed at *ch01*'s `anyhow` usage, with nothing owned/tested in this crate itself — fixed by adding `src/dependencies.rs`, a real `anyhow` dependency declared in this crate's own `Cargo.toml` and used/tested here, with the README updated accordingly. Now 8 tests owned by this crate; `./verify.sh` green. Done.

Later restructuring, prompted by user feedback that the layout wasn't self-explanatory: `nested_workspace_example/` renamed to `independent_workspace/` (clearer about *why* it's separate — it's excluded from the outer workspace on purpose, not "nested" in any Cargo sense); `dependencies.rs`/`features.rs`/`visibility.rs` moved under `src/utils/` alongside `src/bin/`, so the crate's own directory names now separate "library topic modules" from "extra binary target" at a glance; README gained a file map, a Cargo target-discovery diagram, and a formal writeup of the package-only-vs-hybrid `Cargo.toml` distinction (previously only explained in chat). All tests re-verified passing after each change; `./verify.sh` green throughout.
