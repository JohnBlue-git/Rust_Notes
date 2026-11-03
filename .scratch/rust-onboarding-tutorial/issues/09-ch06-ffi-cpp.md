# 09 — ch06_ffi: calling C++ safely

**What to build:** The C++-interop topic crate — using the `cxx` crate to safely bridge to a real C++ class, including exception handling, without hand-written brittle shims.

**Blocked by:** 01

**Status:** ready-for-agent

- [x] `ch06_ffi` crate added to the workspace members (shared with ticket 08 — see Comments)
- [x] README explains why raw FFI doesn't work well for C++ (no stable ABI, name mangling, classes/exceptions) and introduces `cxx` as the safe bridging tool
- [x] A small C++ class, with at least one method that can throw, is compiled and linked into the crate via `cxx`'s build integration
- [x] A test calls the successful path on the C++ class and asserts the expected result
- [x] A test triggers the C++ exception path and asserts it surfaces as a Rust `Result::Err`
- [x] `cargo test --workspace` passes with this crate included

## Comments

Built as the C++ half of the single `ch06_ffi` crate (see ticket 08's Comments for the one-crate-vs-two decision).

- `cpp/account.{h,cpp}` — an `Account` class with a `const` getter (`balance()`), a mutating method that throws (`withdraw()` throws `std::runtime_error` on overdraw, leaving the balance unchanged), and a `new_account()` factory returning `std::unique_ptr<Account>`.
- `src/cpp_bridge.rs` — the `#[cxx::bridge]` declaration: opaque `type Account`, `UniquePtr<Account>`, `self: &Account` and `self: Pin<&mut Account>` methods, and `-> Result<()>` on `withdraw`. `build.rs` compiles it with `cxx_build::bridge(...)`.
- Tests: a successful withdrawal updates the balance, and an overdraw surfaces as `Err(cxx::Exception)` with the exact C++ `what()` message and the balance unchanged.

The README's claims are grounded in this crate's real build output rather than written from memory:

- `nm` output shows the Itanium-mangled symbols (`_ZNK7Account7balanceEv`, the duplicate `C1`/`C2` constructors) next to cxx's unmangled C-ABI shims.
- The generated `withdraw` shim is quoted from `$OUT_DIR`, showing how cxx type-checks the declaration and where it catches the exception.
- Two throwaway probes (run on a scratch copy of the crate, then deleted) checked the claims made about that shim:
  - Declaring `amount: i32` instead of `i64` fails the build: `cannot convert 'void (Account::*)(int64_t)' to 'void (Account::*)(int32_t)'`.
  - Dropping `Result` from `withdraw` and throwing gives `terminate called after throwing an instance of 'std::runtime_error'` and SIGABRT, because the shim is `noexcept` either way.

2 tests for this half; 5 total in `ch06_ffi`, all passing; `cargo build --workspace` warning-free; `./verify.sh` green.

Code review (Standards + Spec axes):

- **Standards: `withdraw` broke the `unsafe extern "C++"` promise.** The promise is that every bridged function is sound for any argument its Rust type allows. But `withdraw(-5)` added money, and `withdraw(i64::MIN)` on a zero balance overflowed the subtraction, which UBSan confirmed. Fixed by throwing `std::invalid_argument` for negative amounts. With `0 ≤ amount ≤ balance` the subtraction can't overflow. Added the `a_negative_withdrawal_is_rejected` test and a README sentence tying it back to the Step 2 lesson that preconditions cover the C/C++ body too.
- **Standards: README claims that were wrong or overstated, all corrected:**
  - "A function template needs a wrapper" was disproven by the reviewer's probe, since cxx's function-pointer assignment deduces the template arguments. Replaced with constructors (a bridge has no way to call one directly, which is why `new_account()` exists). Checked against the cxx 1.0.202 source.
  - "ABI varies between compilers" was overstated, since GCC and Clang share the Itanium ABI on Linux. Reworded to Itanium vs. MSVC, plus the standard-library layer.
  - "The constructor was emitted twice" was wrong: `objdump` shows `C1` is an alias of `C2`, same code.
- **Spec:** every checkbox was satisfied. Doc fixes are recorded in ticket 08's Comments.
- The README now notes that its two by-hand probe checks (mismatched declaration, missing `Result`) can't be passing tests.

Now 3 tests for this half; 8 total in `ch06_ffi`, all passing; `./verify.sh` green, warning-free.
