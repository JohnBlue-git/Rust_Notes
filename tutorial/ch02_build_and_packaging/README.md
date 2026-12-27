# ch02 — Build and Packaging

Cargo, mapped against the CMake/meson concepts you already know. Cargo replaces CMake/meson/make/pkg-config/vcpkg all at once — there's no separate build-system tool to bolt on. Each section below has a runnable, tested example in `src/` — this README points to it rather than repeating the code.

## How Cargo finds and builds these files

`Cargo.toml` never names a single `.rs` file. It only ever configures two kinds of thing: package-level settings that apply to every target (`[dependencies]`, `[features]`, ...), and *targets* — and Cargo only auto-discovers a target's file at a small set of fixed, conventional paths. Everything else is found by Rust's own `mod` keyword, forming a module tree Cargo never looks at directly:

```
Cargo.toml
├─ [package]        this crate's identity (name/version/edition)
├─ [dependencies]    anyhow — usable from every target below
├─ [features]        extra_greeting — a cfg() flag usable from every target below
│
├─ src/lib.rs                       the library target (Cargo's default path — no [lib] section needed)
│    └─ pub mod utils;               ── resolved by rustc, not Cargo, to src/utils/mod.rs
│         ├─ pub mod dependencies;   ── src/utils/dependencies.rs
│         ├─ pub mod features;       ── src/utils/features.rs
│         └─ pub mod visibility;     ── src/utils/visibility.rs
│
└─ src/bin/example_cli/main.rs      its own binary target, named after the directory (`example_cli`) —
                                     Cargo's default path for a binary with its own supporting files
```

Two things worth taking away from this:

1. **Cargo finds targets by path convention, not by a file list.** `src/lib.rs` is always the library target if it exists. Under `src/bin/`, either a plain `<name>.rs` file *or* a `<name>/main.rs` directory becomes its own binary target named `<name>` — the directory form is for a binary that outgrows one file and wants private helper modules of its own. Neither form needs a `Cargo.toml` entry — contrast this with CMake, where every target and every source file feeding it is named explicitly.
2. **Everything below those root files is Rust's problem, not Cargo's.** `src/utils/dependencies.rs`, `features.rs`, and `visibility.rs` exist as compiled code *only* because `src/utils/mod.rs` says `pub mod dependencies;` etc. Delete that line and the file would sit on disk, unused, with no error — Cargo doesn't scan directories for stray `.rs` files, it only ever starts from a target's one root file and follows `mod` declarations from there. This is also why one package can have only **one** library target: there's no path convention (or `mod` trick) that gives a second, independent `[lib]` to just one binary — a file named `lib.rs` sitting under `src/bin/example_cli/` would just be an unused file, or at best an ordinary private submodule of that one binary, never a real, separately-reusable library.

(All of Cargo's default paths *can* be overridden — an explicit `path = "..."` key in a `[lib]` or `[[bin]]` table — but that's opting out of Cargo's own auto-discovery, so nothing in this repo does it.)

## Cargo.toml arrangements: three kinds, and which ones can coexist

A `Cargo.toml` is one of three kinds, depending on which of two tables it has. All three appear somewhere in this small example:

| Kind | Has `[package]`? | Has `[workspace]`? | Where it appears here |
|---|---|---|---|
| Package-only | yes | no | This crate's own `Cargo.toml` — like every other `ch0N_*` crate in the repo. |
| Virtual workspace | no | yes | The repo-root `Cargo.toml` (`ch01`...`ch06` are its `members`) — coordinates member crates but isn't a crate itself. |
| Hybrid | yes | yes | `independent_workspace/Cargo.toml` — simultaneously the `app` package and the workspace root for `engine`. |

Which kind a given directory *can* be isn't a free choice — it's decided by whether an ancestor workspace already claims it. Cargo finds a crate's workspace by walking up the directory tree for the nearest ancestor `Cargo.toml` with a `[workspace]` table; this crate's ancestor is the repo root, which already lists it in `members`. A crate can't be a member of one workspace *and* the root of another — declaring `[workspace]` in this crate's own `Cargo.toml` produces exactly this error:

```
error: multiple workspace roots found in the same workspace:
  /workspace/tutorial/ch02_build_and_packaging
  /workspace
```

That's why every other crate in this repo (including this one) is stuck being package-only: the repo-root virtual workspace already claims them. `independent_workspace/` is exempt only because it's deliberately left out of the repo root's `members` list — nothing claims it, so it's free to be its own hybrid root. That exemption is the entire reason it exists as a separate directory: this crate demonstrates the "ordinary member of a bigger workspace" case (package-only, like every sibling crate); `independent_workspace/` demonstrates the "self-contained workspace with its own sub-project" case (hybrid, deliberately excluded). The two don't connect through Cargo at all — the only link is `independent_workspace_test` in [`src/lib.rs`](src/lib.rs) manually shelling out to `cargo test --workspace` inside it. See "Workspaces as the sub-project mechanism" below for the hybrid case in more detail.

## File map

Each file below backs exactly one section of this README — nothing under `src/` is shared between sections:

| Path | Section | What it is |
|---|---|---|
| `Cargo.toml` | Dependency declarations, Features and build profiles | This crate's own manifest: its `anyhow` dependency and its `[features]` table. |
| `src/lib.rs` | Binary vs. library targets | The library target itself, plus the `pub mod utils;` declaration that pulls in everything under `src/utils/`. |
| `src/bin/example_cli/main.rs` | Binary vs. library targets | An extra binary target, auto-discovered by Cargo (see that section for why it's a directory, and why it's not `src/main.rs`). |
| `src/utils/dependencies.rs` | Dependency declarations | Uses this crate's own `anyhow` dependency. |
| `src/utils/visibility.rs` | Visibility | `pub`/`pub(crate)`/private, proved by doctests. |
| `src/utils/features.rs` | Features and build profiles | The `#[cfg(feature = "...")]`-guarded code the `[features]` table controls. |
| `independent_workspace/` | Workspaces as the sub-project mechanism | A complete, separate Cargo workspace — not a module of this crate at all, see that section. |

## Binary vs. library targets

See [`src/lib.rs`](src/lib.rs) (the library target) and [`src/bin/example_cli/main.rs`](src/bin/example_cli/main.rs) (an extra binary target in the same crate).

| C++ (CMake) | C++ (Meson) | Rust (Cargo) | Note |
|---|---|---|---|
| `add_library(mylib ...)` | `library('mylib', ...)` (or `static_library()`/`shared_library()` to force one kind) | `[lib]` target — `src/lib.rs` | One library target per crate — no second, binary-scoped library is possible (see "How Cargo finds and builds these files" above). |
| `add_executable(myapp ...)` | `executable('myapp', ...)` | `[[bin]]` target — `src/main.rs`, or `src/bin/<name>.rs`, or `src/bin/<name>/main.rs` | Cargo auto-discovers any of these as additional binary targets — no manifest entry needed, unlike CMake's and Meson's explicit `add_executable()`/`executable()` call per target. |
| one `CMakeLists.txt` defining both a library and an executable that links it | one `meson.build` calling both `library()` and `executable()`, the executable given `link_with: mylib` | one crate with both a `[lib]` and a `src/bin/**` target, the binary calling the library's `pub` items directly | Same "one project, multiple targets" shape. |

`example_cli` deliberately lives under `src/bin/` rather than as a plain `src/main.rs`. Those are two different Cargo mechanics: `src/main.rs` gives a crate *one* default binary sharing the package's own name (the ordinary, single-executable case, already familiar from C++) — `src/bin/` is what lets a crate that *also* has a `src/lib.rs` gain any number of extra, independently-named binaries with no `Cargo.toml` entry at all. That auto-discovery is the part with no CMake equivalent, so that's the mechanic this example exists to show.

It's the **directory** form specifically (`src/bin/example_cli/main.rs`, rather than a flat `src/bin/example_cli.rs`) because that's what a binary uses once it wants private helper modules of its own — a `mod` tree scoped to just that one binary, not shared with the crate's library or any other binary. A single flat file works exactly as well for a binary with no such needs; the directory form costs nothing extra, so this example uses it to show that shape exists.

## Dependency declarations

See [`src/utils/dependencies.rs`](src/utils/dependencies.rs) for this crate's own registry dependency (`anyhow`, already familiar from `ch00_syntax_basics` — the point here isn't a new crate, it's that this crate has its own real declaration+usage, not just a pointer at another one's).

| C++ (CMake) | C++ (Meson) | Rust (Cargo) | Note |
|---|---|---|---|
| `find_package(fmt REQUIRED)` + `target_link_libraries(mytarget PRIVATE fmt::fmt)` | `fmt_dep = dependency('fmt')` + `dependencies: [fmt_dep]` on the target | one line in `Cargo.toml`'s `[dependencies]` table (`anyhow = "1"`, used in `src/utils/dependencies.rs`) | Meson's `dependency()` still searches the system (pkg-config, CMake config files, or a system search) the same way `find_package` does — no separate find-then-link steps like CMake, but still no registry/download the way Cargo has crates.io. |
| linking a local subdirectory library (`add_subdirectory` + `target_link_libraries`) | `subproject('engine')` + `.get_variable('engine_dep')` to obtain a `declare_dependency()`-produced object, then `dependencies: [engine_dep]` | a path dependency (`engine = { path = "engine" }`, in [`independent_workspace/Cargo.toml`](independent_workspace/Cargo.toml)) | Meson's `subproject()` is actually the closer analog to a Cargo path dependency — each subproject has its own `meson.build`/`project()`, like each crate has its own `Cargo.toml`, whereas CMake's `add_subdirectory()` stays part of one project. |

## Visibility

See [`src/utils/visibility.rs`](src/utils/visibility.rs). The analogy below is approximate — CMake's PUBLIC/PRIVATE/INTERFACE control whether a *dependency* propagates to a target's consumers, while Rust's visibility controls whether a *symbol* is reachable at all — but both answer the same question: what does the outside world get to see? Meson's analogy is looser still: it has no equivalent of CMake's three-way PUBLIC/PRIVATE/INTERFACE keyword, only whether a requirement is bundled into a `declare_dependency()` (propagates to consumers) or passed directly to one target (doesn't). The three doctests in `visibility.rs` don't just assert this in prose — each one is compiled as genuinely external code by rustdoc, so they actually prove the boundary (a plain `#[test]` inside the crate can't, since it's already "inside").

| C++ (CMake) | C++ (Meson) | Rust | Note |
|---|---|---|---|
| PUBLIC/INTERFACE-visible member | requirements bundled into a `declare_dependency()` (its `link_with`/`include_directories`/`dependencies` propagate to anything that lists it as a dependency) | `pub` | Reachable from anywhere, including external dependents. |
| PRIVATE dependency (visible to this project's own targets, not exported) | arguments given directly to `library()`/`executable()` (e.g. `link_with:`, `c_args:`) without going through a `declare_dependency()` — stay local to that target | `pub(crate)` | Reachable anywhere inside this crate, not from an external one. |
| a symbol never installed or exported at all | no build-system-level equivalent — only per-language/linker visibility attributes, or `gnu_symbol_visibility` on a `library()` | private (no keyword) | Reachable only within its own module and children. Neither CMake nor Meson has a real equivalent here: both operate at "which target's flags reach which other target," not at Rust's finer, language-enforced module/symbol visibility — C++ has no unit comparable to a crate. |

## Workspaces as the sub-project mechanism

See [`independent_workspace/`](independent_workspace/) — a small, complete Cargo workspace of its own, kept deliberately separate from this repo's top-level workspace so it stays a self-contained, copy-pasteable demo (see "Cargo.toml arrangements" above for why it has to be separate). Its own [`Cargo.toml`](independent_workspace/Cargo.toml) plays double duty as **both** the workspace root **and** the `app` package (`src/main.rs` right there at its own root) — only `engine/`, the library subproject `app` depends on, needs its own subdirectory. That mirrors how a real CMake project usually looks: the top-level `CMakeLists.txt` builds the app directly and just `add_subdirectory()`s a library, rather than nesting the app itself one directory deeper too. This crate's own tests prove the nested workspace actually builds and passes by shelling out to `cargo test --workspace` inside it (see `independent_workspace_test` in [`src/lib.rs`](src/lib.rs)) — so it's still covered by the single outer `cargo test --workspace` seam even though it isn't a member of the outer workspace.

| C++ (CMake) | C++ (Meson) | Rust (Cargo) | Note |
|---|---|---|---|
| a top-level `CMakeLists.txt` with `add_subdirectory()` for each library, building the app directly itself | a top-level `meson.build` with `subproject('engine')` for the library, `executable()` defined directly in that same file for the app | a workspace `Cargo.toml` that also has its own `[package]` (the app), with `members = [...]` naming only the library subdirectories | The root manifest is both the workspace root and a regular member — not required (a workspace can instead have no root package, i.e. a "virtual manifest"), but a natural fit when there's a clear "main" package no different from the subdirectory libraries feeding it. |
| `target_link_libraries(app PRIVATE engine)` between subdirectories | `engine_dep = subproject('engine').get_variable('engine_dep')`, then `dependencies: [engine_dep]` on `executable('app', ...)` | `engine = { path = "engine" }` in the root `Cargo.toml`'s `[dependencies]` | Declared the same way any other dependency is. Meson is more opinionated about physical layout than Cargo here: a `subproject()` conventionally lives under a `subprojects/` directory, whereas a Cargo path dependency can point anywhere. |

## Features and build profiles

See [`src/utils/features.rs`](src/utils/features.rs) and this crate's own [`Cargo.toml`](Cargo.toml) (`[features]` table).

| C++ (CMake) | C++ (Meson) | Rust (Cargo) | Note |
|---|---|---|---|
| `option(WITH_EXTRA "..." ON)` + `#ifdef WITH_EXTRA` | `option('with_extra', type: 'boolean', value: true)` in `meson.options` + `if get_option('with_extra')` in `meson.build` | a `[features]` entry + `#[cfg(feature = "...")]` | The flag and the guarded code are still split in all three — the flag lives in the manifest/options file, the guard in the source — but Cargo's is declared/discovered the same way as any other config, not a separate DSL/file the way Meson's `meson.options` is. |
| `-DCMAKE_BUILD_TYPE=Debug` / `=Release` + associated compiler flags | `meson setup builddir --buildtype=debug` / `=release` (also `debugoptimized`, `minsize`, `plain`) | `cargo build` (dev profile, default) / `cargo build --release`, with `[profile.dev]`/`[profile.release]` overrides in `Cargo.toml` | One difference worth knowing up front: **Cargo profiles are workspace-wide**, not per-member — a member crate's own `[profile.*]` table is silently ignored (with a warning) once it joins a workspace. This repo's `[profile.release]` override lives in the [root `Cargo.toml`](../Cargo.toml), not in this crate's. |
