# 08 — ch06_ffi: calling C safely

**What to build:** The C-interop topic crate — the raw FFI mechanism first, then the tooling that makes it practical for a real C library.

**Blocked by:** 01

**Status:** ready-for-agent

- [x] `ch06_ffi` crate added to the workspace members (shared with ticket 09 — see Comments)
- [x] README explains the raw `unsafe extern "C"` mechanism for calling C functions and why it's unsafe
- [x] A small C library is compiled and linked into the crate (e.g. via the `cc` crate in `build.rs`)
- [x] `bindgen` is used to generate the Rust bindings from that library's header, rather than hand-transcribing signatures
- [x] A test calls into the linked C library through the generated bindings and asserts the expected return value
- [x] `cargo test --workspace` passes with this crate included

## Comments

This ticket and 09 originally named two separate crates (`ch06_ffi_c`, `ch06_ffi_cpp`), while spec.md's Implementation Decisions list a single `ch06_ffi` crate. User decided on the single crate, matching spec.md and the ch01 precedent (tickets 02/03 both build `ch01_syntax_basics`). This ticket's content is the C half of that crate.

Implemented as two modules plus a tiny C library:

- `src/raw_extern_c.rs` — the raw mechanism with no tooling: a hand-written `unsafe extern "C"` declaration of libc's `strlen`, wrapped in a safe `c_string_length(&CStr)`. Uses libc rather than the crate's own C library so the mechanism is shown separately from any build tooling. README explains why `unsafe` appears twice: on the declaration (Rust can't check it matches the C definition) and on each call (C's pointer preconditions are invisible to the borrow checker).
- `c/mathlib.{h,c}` — `mathlib_sum(const int*, size_t)` (pointer + length) and `mathlib_manhattan_distance(mathlib_point, mathlib_point)` (a struct passed by value). `build.rs` compiles it with `cc` and runs `bindgen` over the header into `$OUT_DIR`, with an allowlist to keep `<stddef.h>`'s declarations out.
- `src/c_bindgen.rs` — `include!`s the generated bindings into a private `sys` module and exposes safe wrappers (`sum(&[i32])`, `manhattan_distance`).

The README embeds bindgen's actual output (reformatted, since the toolchain image has no `rustfmt`), including its compile-time struct layout assertions, and explains why they matter.

Needed a toolchain image change: `bindgen` requires libclang, so `docker/Dockerfile` now also installs `libclang-dev`.

3 tests for this half (1 in `raw_extern_c.rs`, 2 in `c_bindgen.rs`), all passing; `cargo build --workspace` warning-free; `./verify.sh` green.

Code review (Standards + Spec axes):

- **Standards: C undefined behavior reachable from the "safe" wrappers.** This was a real defect, and it contradicted the module's own premise that each wrapper guarantees its C function's preconditions. Confirmed with UBSan: signed overflow in `mathlib_sum` via `sum(&[i32::MAX, 1])`, and `abs(INT_MIN)` / subtraction overflow in `mathlib_manhattan_distance`. Fixed by making both C functions defined for every input:
  - `mathlib_sum` became `bool mathlib_sum(const int*, size_t, int *out)`, which checks before each addition and returns `false` on overflow. The Rust wrapper is now `sum(&[i32]) -> Option<i32>`. This also shows the common out-pointer + status-return C API shape.
  - `mathlib_manhattan_distance` widens to `long long` before subtracting and returns `long long`, so the wrapper returns `i64`.
  - Re-checked under UBSan with the same extreme inputs: clean.
  - Two new tests cover overflow and extreme coordinates.
  - The README now says outright that a C function's preconditions include every undefined-behavior path in its body, not just pointer validity.
- **Standards nits, also applied:**
  - README notes that `unsafe` on an `extern` block is optional in edition 2021 (required from 2024) and that `safe fn` exists (1.82+).
  - README explains that bindgen's layout asserts check against clang's reading of the header, not against `cc`'s object code.
  - Dropped `allowlist_type` (the function allowlist already pulls in `mathlib_point`) and the `rerun-if-changed` for `src/cpp_bridge.rs` (`cxx_build` already prints it — confirmed in the build script output).
- **Spec:** every checkbox was satisfied.
  - Fixed: the README now states which bindgen/cxx versions the pasted build output came from, `docker/README.md` mentions libclang, and the `nm` listing includes `new_account`.
  - Left as is: the one-line `cc::Build` call in the mapping table (flagged as a small drift risk). It tells the reader more than a bare name.

Now 5 tests for this half (1 in `raw_extern_c.rs`, 4 in `c_bindgen.rs`); `./verify.sh` green, warning-free.
