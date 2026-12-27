# ch06 — FFI: calling C and C++ from Rust

A C++ codebase rarely moves to Rust all at once. For a long time, new Rust
code has to call the C and C++ code that's still there. This chapter builds
that up in three steps, each with a runnable, tested example in `src/`:

1. the raw `extern "C"` mechanism ([`src/raw_extern_c.rs`](src/raw_extern_c.rs)),
2. a real C library compiled with `cc` and bound with `bindgen` ([`src/c_bindgen.rs`](src/c_bindgen.rs), [`c/`](c/)),
3. a real C++ class, exceptions included, bridged with `cxx` ([`src/cpp_bridge.rs`](src/cpp_bridge.rs), [`cpp/`](cpp/)).

All the native compilation happens in [`build.rs`](build.rs), Cargo's
build-script hook. Cargo compiles and runs it before compiling the crate
itself.

## Mapping table

| C++ | Rust | Note |
|---|---|---|
| `extern "C" int f(int);` | `unsafe extern "C" { fn f(x: c_int) -> c_int; }` | Same declaration, but Rust can't see the C side to check it, so the declaration block and (by default) every call are `unsafe`. See [`src/raw_extern_c.rs`](src/raw_extern_c.rs). |
| `const char*` (NUL-terminated) | `&CStr` / `CString` | A Rust `&str` isn't NUL-terminated. Never pass one's pointer where C expects a C string. |
| a C `struct` | `#[repr(C)] struct` | Without `#[repr(C)]`, Rust is free to reorder fields. |
| `#include "mathlib.h"` | `bindgen` in `build.rs` | C++ reads a C header directly. `rustc` can't parse C, so `bindgen` translates the header into Rust declarations at build time. See [`src/c_bindgen.rs`](src/c_bindgen.rs). |
| `add_library(mathlib STATIC mathlib.c)` + `target_link_libraries` | `cc::Build::new().file("c/mathlib.c").compile("mathlib")` in `build.rs` | `cc` invokes the system C compiler and emits the link directives for you. |
| hand-written `extern "C"` shim functions wrapping a C++ class | `#[cxx::bridge]` | `cxx` generates both sides of that shim layer from one declaration and type-checks the C++ side against the real header. See [`src/cpp_bridge.rs`](src/cpp_bridge.rs). |
| `std::unique_ptr<T>` | `cxx::UniquePtr<T>` | Owns a C++ object from Rust. Dropping it runs the C++ destructor. |
| non-`const` `T&` | `Pin<&mut T>` | Rust never moves a C++ object, since it may hold pointers into itself. See below. |
| `try { ... } catch (const std::exception& e)` | `Result<T, cxx::Exception>`, `e.what()` | Only for functions the bridge declares as returning `Result`. See below. |

## Step 1: the raw mechanism, `extern "C"`

[`src/raw_extern_c.rs`](src/raw_extern_c.rs) declares libc's `strlen` by
hand and calls it. No build step is needed, since every Rust program on
Linux already links libc.

`unsafe` shows up twice, for two different reasons:

- **On the declaration** (`unsafe extern "C" { ... }`): Rust links by symbol
  name only. It never sees the C definition, so if you declare `strlen`
  with the wrong parameter or return type, it still compiles and links,
  then misbehaves at run time. The `unsafe` is you vouching that the
  declaration is right. It's required from edition 2024, and this
  edition-2021 crate writes it anyway so the promise is visible.
- **On every call** (`unsafe { strlen(p) }`): C's preconditions — the
  pointer is valid, the string is NUL-terminated, it stays alive for the
  call — are invisible to the borrow checker. The `unsafe` is you vouching
  that they hold. Functions in the block are unsafe to call by default.
  Since Rust 1.82 you can declare one as `safe fn` instead, but that's
  only correct when no argument its Rust types allow can cause undefined
  behavior. That's never true of `strlen`, which dereferences a raw
  pointer.

The idiom is to confine each unsafe call to one small safe function whose
*Rust signature* guarantees the preconditions. For `strlen` that's
`c_string_length(s: &CStr)`: a `&CStr` is always a live, NUL-terminated
string, so the function is safe to call with any argument its type allows.
A `// SAFETY:` comment on the `unsafe` block says why. It's similar to
wrapping a C API in a small C++ class, except that callers have no way to
bypass the wrapper and make the raw call themselves without writing
`unsafe`.

## Step 2: a real C library, with `cc` and `bindgen`

[`c/mathlib.h`](c/mathlib.h) / [`c/mathlib.c`](c/mathlib.c) is a tiny C
library with two functions:

- `mathlib_sum` takes a pointer-plus-length array. It writes its result
  through an out-pointer and returns `false` on overflow, a common C API
  shape.
- `mathlib_manhattan_distance` takes a struct by value.

[`build.rs`](build.rs) does two
things with it:

1. `cc` compiles `mathlib.c` into `libmathlib.a` and tells Cargo to link it.
2. `bindgen` parses `mathlib.h` with libclang (installed in the
   [toolchain image](../docker/Dockerfile) for this) and writes Rust
   declarations to `$OUT_DIR/mathlib_bindings.rs`. `src/c_bindgen.rs` pulls
   that file in with `include!`.

This is what `bindgen` 0.73 generated, reformatted here (bindgen runs
`rustfmt` on its output when it's installed, and the toolchain image
doesn't include it):

```rust
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct mathlib_point {
    pub x: ::std::os::raw::c_int,
    pub y: ::std::os::raw::c_int,
}
#[allow(clippy::unnecessary_operation, clippy::identity_op)]
const _: () = {
    ["Size of mathlib_point"][::std::mem::size_of::<mathlib_point>() - 8usize];
    ["Alignment of mathlib_point"][::std::mem::align_of::<mathlib_point>() - 4usize];
    ["Offset of field: mathlib_point::x"][::std::mem::offset_of!(mathlib_point, x) - 0usize];
    ["Offset of field: mathlib_point::y"][::std::mem::offset_of!(mathlib_point, y) - 4usize];
};
unsafe extern "C" {
    pub fn mathlib_sum(
        values: *const ::std::os::raw::c_int,
        len: usize,
        out: *mut ::std::os::raw::c_int,
    ) -> bool;
}
unsafe extern "C" {
    pub fn mathlib_manhattan_distance(a: mathlib_point, b: mathlib_point) -> ::std::os::raw::c_longlong;
}
```

Four things to notice:

- **It's the same kind of `extern "C"` block Step 1 writes by hand.**
  `bindgen` removes the transcription work, not the `unsafe`. The C
  functions are still unsafe to call, so [`src/c_bindgen.rs`](src/c_bindgen.rs)
  still wraps each one in a safe function with the same kind of
  `// SAFETY:` comment. `sum(&[i32]) -> Option<i32>` turns a slice into
  the pointer-plus-length pair, passes `&mut total` as the out-pointer,
  and turns the `bool` into an `Option`.
- **A C function's preconditions include every undefined-behavior path in
  its body, not just pointer validity.** Signed overflow is undefined
  behavior in C. A plain `int` sum reaches it with `sum(&[i32::MAX, 1])`,
  and `abs(a.x - b.x)` reaches it with `i32::MIN` coordinates. Either one
  would make the "safe" wrapper unsound. That's why `mathlib_sum` checks
  before each addition and `mathlib_manhattan_distance` widens to
  `long long` before subtracting. The tests exercise both with extreme
  values. If a C library you're wrapping isn't defined for every input,
  the safe wrapper has to reject the bad inputs before calling it.
- **The `const _` block is a compile-time layout check.** Each line only
  compiles if the Rust struct's size, alignment, or field offset matches
  what clang computed from the header. This is the transcription error
  FFI is known for: getting a field order or an `int`-vs-`long` wrong
  compiles fine by hand and corrupts memory at run time. The check
  compares Rust against clang's reading of the header, though, not against
  the object code. It can't catch `cc` compiling `mathlib.c` with
  different flags, such as a `-D` that changes the struct. For the
  function signatures, the protection is that `mathlib.c` includes the
  same `mathlib.h` that `bindgen` reads.
- **The type mapping is explicit**: C's `int` becomes `c_int`,
  `long long` becomes `c_longlong`, `size_t` becomes `usize`, and `bool`
  becomes `bool`. The `allowlist_function` call in `build.rs` keeps out
  the unrelated declarations the standard headers would otherwise drag
  in. `mathlib_point` comes along automatically because a function
  uses it.

## Step 3: C++, and why raw FFI isn't enough

An `extern "C"` block can only speak the C ABI. A C++ class doesn't have
one:

- **Name mangling.** The C library's symbols are just `mathlib_sum` and
  `mathlib_manhattan_distance`. Here are `cpp/account.cpp`'s symbols, as
  `nm` reports them from this crate's build:

  ```
  _Z11new_accountl           new_account(long)
  _ZNK7Account7balanceEv     Account::balance() const
  _ZN7Account8withdrawEl     Account::withdraw(long)
  _ZN7AccountC1El            Account::Account(long)
  _ZN7AccountC2El            Account::Account(long)
  ```

  Even the free function is mangled. The name encodes the class, the
  `const` qualifier, and the parameter types. The `l` is `long`, because
  that's what `std::int64_t` is on 64-bit Linux. On a platform where it's
  `long long`, the symbol changes, and MSVC uses an entirely different
  mangling scheme. The one constructor even has two symbols (`C1`/`C2`,
  the complete-object and base-object variants), which here are aliases
  for the same code. There's no single stable name to write in an
  `extern` block.
- **No stable ABI.** The C++ standard defines no ABI. Each platform has
  its own: the Itanium C++ ABI that GCC and Clang share on Linux and
  macOS (the mangling above is Itanium), and MSVC's on Windows. The
  standard library adds a second layer. `std::string`/`std::vector`
  layouts differ between libstdc++ and libc++, and libstdc++ itself has
  two `std::string` ABIs (pre- and post-C++11). Rust's `extern` blocks
  implement none of these.
- **Classes, overloads, templates** have no C-level representation at all.
- **Exceptions.** A C++ exception unwinding into Rust frames through an
  `extern "C"` function is undefined behavior.

The traditional C++ answer is a hand-written shim layer: `extern "C"`
functions that take an opaque pointer, call the method, and catch every
exception. That works, but it's written twice by hand (the C++ shims and
the Rust declarations), and nothing checks that the two halves agree.

### What `cxx` does instead

[`src/cpp_bridge.rs`](src/cpp_bridge.rs) declares the boundary once, in a
`#[cxx::bridge]` module: an opaque `type Account;`, a factory returning
`UniquePtr<Account>`, and two methods. From that one declaration, `cxx`
generates the Rust side *and* the C++ shim layer, and `build.rs`
(`cxx_build::bridge(...)`) compiles the generated C++ together with
[`cpp/account.cpp`](cpp/account.cpp). Those shims show up in `nm` as
plain, unmangled C-ABI symbols: `cxxbridge1$202$Account$balance`,
`cxxbridge1$202$Account$withdraw`, and so on. (`202` is cxx's patch
version: this output, like the `bindgen` output above, was captured from
the versions in `Cargo.lock`, cxx 1.0.202 and bindgen 0.73.2. A newer
version may generate slightly different code.)

This is the generated shim for `withdraw`, from
`$OUT_DIR/cxxbridge/sources/ch06_ffi/src/cpp_bridge.rs.cc`:

```cpp
::rust::repr::PtrLen cxxbridge1$202$Account$withdraw(::Account &self, ::std::int64_t amount) noexcept {
  void (::Account::*withdraw$)(::std::int64_t) = &::Account::withdraw;
  ::rust::repr::PtrLen throw$;
  ::rust::behavior::trycatch(
      [&] {
        (self.*withdraw$)(amount);
        throw$.ptr = nullptr;
      },
      ::rust::detail::Fail(throw$));
  return throw$;
}
```

- **The second line is the type check.** It assigns the real
  `Account::withdraw` to a member-function pointer of the type the bridge
  *declared*. If the declaration is wrong (for example `amount: i32`),
  g++ rejects it and the build fails:
  `cannot convert 'void (Account::*)(int64_t)' ... to 'void (Account::*)(int32_t)'`.
  A mismatch that Step 1 would let through silently becomes a compile
  error here.
  This was checked by hand on a scratch copy of the crate, like the
  `std::terminate` behavior below. Neither can be a passing test, since
  one fails the build and the other aborts the test binary.
- **The `trycatch` is the exception translation.** Because the bridge
  declares `fn withdraw(...) -> Result<()>`, the C++ call runs inside a
  try/catch. A thrown `std::exception` comes back to Rust as
  `Err(cxx::Exception)`, and `.what()` returns its message. The
  `a_thrown_cpp_exception_surfaces_as_err` test asserts both the exact
  message and that the balance is unchanged afterwards.
- **Declare `Result` on everything that can throw.** The shim is `noexcept`
  either way. Without `Result`, there's no try/catch inside it, so a throw
  calls `std::terminate`. Checked directly against this crate:
  `terminate called after throwing an instance of 'std::runtime_error'`,
  and the process dies with SIGABRT.

Two more things differ from Step 2:

- **One `unsafe`, not one per call.** `unsafe extern "C++"` is where you
  vouch, once, that these functions are sound to call with any arguments
  their Rust types allow. Because `cxx` has already checked the signatures
  and handles exceptions, call sites need no `unsafe` and no hand-written
  safe wrapper. The tests call `account.balance()` directly. The promise
  covers the C++ body too, as in Step 2. That's why `withdraw` rejects a
  negative amount: otherwise `withdraw(i64::MIN)` on a zero balance would
  overflow the subtraction, which is undefined behavior. The
  `a_negative_withdrawal_is_rejected` test covers it.
- **Rust never holds an `Account` by value.** Its size isn't known to
  Rust, and a C++ object may hold pointers into itself, which a Rust move
  (a plain byte copy) would break. So it lives behind `UniquePtr`, `&`, or
  `Pin<&mut>`. That's why the mutating method is declared
  `self: Pin<&mut Account>`, and the tests call it as
  `account.pin_mut().withdraw(30)`.

`cxx` deliberately covers a subset of C++. It's for a boundary you design,
not for binding an existing C++ API wholesale. A bridge has no way to
call a C++ constructor directly, for example, which is why `cpp/account.h` has a
`new_account()` factory returning `std::unique_ptr`. For generating
bridges from existing headers, look at `autocxx`, which is built on
`bindgen` and `cxx`.

## The include path convention

`include!("ch06_ffi/cpp/account.h")` in the bridge, and
`#include "account.h"` in `account.cpp`, are resolved at the crate and
source-file boundaries respectively.
the crate, prefixed by the crate's own name. `cxx_build` puts the crate on
the C++ include path under that name, so the same path works from Rust and
from C++.
