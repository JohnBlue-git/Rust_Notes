# ch00 — Syntax Basics

Core Rust syntax, mapped against the C++ you already know. Each section below
has a runnable, tested example in `src/` — this README points to it rather
than repeating the code, so there's only one copy to keep correct. The next
chapter develops the OOP and functional patterns introduced by these building
blocks.

## Variables, types, and default immutability

See [`src/variables.rs`](src/variables.rs).

| C++ | Rust | Note |
|---|---|---|
| `int x = 5;` (mutable by default) | `let mut x = 5;` | Rust bindings are **immutable by default**; `let x = 5;` cannot be reassigned. |
| `const int x = 5;` | `let x = 5;` | Plain `let` is Rust's "const by default" case, not the exception. |
| `int`, `long`, `double`, `bool`, `char` | `i32`, `i64`, `f64`, `bool`, `char` | Rust's integer types spell out their bit width. |
| `std::string` | `String` | Owned, growable, UTF-8 string. |
| a variable declared inside `{ }` isn't visible outside it | same — block scoping is identical | Using a block-scoped binding after its block ends is a compile error either way. |
| re-declaring a variable in an inner scope | shadowing: `let x = ...;` again in the same scope | Rebinds the name (can even change type), not the same as mutation. |
| a variable of the same name declared in a nested `{ }` block | shadowing inside a nested block | Scoped to that block — the outer binding is untouched once the inner block ends; two separate bindings, not a reassignment. |

## Ownership, moves, and borrowing ("copy or reference")

See [`src/ownership.rs`](src/ownership.rs).

| C++ | Rust | Note |
|---|---|---|
| pass-by-value (copies) | pass-by-value of a `Copy` type (e.g. `i32`) | Cheap, implicit copy, original stays usable. |
| pass-by-value with `std::move` | pass-by-value of a non-`Copy` type (e.g. `String`) | The value is *moved*; the original binding becomes unusable — enforced at compile time. |
| `const T&` | `&T` | Immutable borrow; caller keeps ownership. |
| `T&` | `&mut T` | Mutable borrow; Rust allows only one live mutable borrow at a time. |
| destructor runs at end of scope (RAII) | `Drop` impl runs at end of scope | Same deterministic timing — reverse declaration order on scope exit either way (`LoudDrop` in `ownership.rs`). |
| manual `delete`/`free`, and the double-free/use-after-free bugs that come with getting it wrong | nothing to call — the owner's `Drop` handles it | Freeing early or twice isn't a runtime bug to avoid here; the compiler won't let a moved-from or out-of-scope value be used at all (see the `compile_fail` example on `take_ownership`). |

## Lifetimes

See [`src/lifetimes.rs`](src/lifetimes.rs). No C++ equivalent — C++ trusts you not to keep a reference/pointer around past what it points to; Rust's borrow checker verifies it at compile time instead.

| C++ | Rust | Note |
|---|---|---|
| a dangling pointer/reference — compiles, undefined behavior at runtime | a dangling reference — **fails to compile** | The classic `fn dangle() -> &String` case: no lifetime could make that return type valid, so the compiler rejects it outright. |
| (no equivalent — tracked by the programmer, if at all) | `'a` lifetime annotations | Don't change how long anything lives; they describe how several references' lifetimes relate to each other so the compiler can check none outlives what it points to. Usually elided (inferred) — explicit `'a` is only needed when that relationship is ambiguous, e.g. a function returning a reference derived from one of two input references (`longest`). |
| a `const std::string&` member, valid only as long as the referenced string is (unchecked, by convention) | `struct Excerpt<'a> { part: &'a str }` | The lifetime parameter turns that same relationship into a compile-time-checked constraint instead of a comment. |

## `const`, `static`, and `inline`

See [`src/const_and_static.rs`](src/const_and_static.rs). C++ overloads `static` (and to a lesser extent `inline`) for several unrelated jobs; Rust gives each one a separate, narrower tool.

| C++ | Rust | Note |
|---|---|---|
| `constexpr`/`const` (compile-time value) | `const` | Copied in at every use site; no fixed memory address is guaranteed either way. |
| `static` local variable in a function | a `static` item declared inside the function | Same persists-across-calls behavior, but the initializer must be a compile-time constant expression, not arbitrary runtime code that runs once on first call. |
| a `static` local needing runtime-computed, lazy initialization | `std::sync::OnceLock` | Rust's replacement for the hidden guard variable C++ uses for lazy static init. |
| `static` at namespace/file scope (internal linkage) | a private module-level `static` | Rust controls visibility with `pub`/privacy, not with `static` itself. |
| `static constexpr` class member | an associated `const` in an `impl` block | Lives on the type, not an instance — Rust structs have no "static field" syntax. |
| `static` member function | an associated function with no `self` parameter | Called as `Type::function()`, same shape as C++'s `ClassName::func()`. |
| a mutable `static` member variable shared across instances | a module-level `static` wrapped in an `Atomic*`/`Mutex` (`Widget`/`widgets_created`) | No direct struct-level equivalent; a raw mutable `static` requires `unsafe`, so idiomatic Rust reaches for an atomic/mutex-guarded one instead. |
| `inline` function | `#[inline]` / `#[inline(always)]` / `#[inline(never)]` | Pure optimizer hint here — unlike C++, it doesn't also relax the one-definition rule, since Rust crates aren't assembled from headers textually included into multiple translation units. |

## Operators

See [`src/operators.rs`](src/operators.rs).

| C++ | Rust | Note |
|---|---|---|
| `+ - * / %`, `== != < > <= >=`, `&& \|\| !`, `& \| ^ << >>` | same spelling | Arithmetic, comparison, logical, and bitwise operators are unchanged. |
| `operator+` member/free function overload | `impl std::ops::Add for T` | Overloading is done by implementing the matching trait from `std::ops`. |

## Console I/O

See [`src/io_console.rs`](src/io_console.rs).

| C++ | Rust | Note |
|---|---|---|
| `std::cout << value << std::endl;` | `println!("{value}");` | Formatting is part of the macro, not chained `<<`. |
| `std::cin >> line;` | `std::io::stdin().lock().read_line(&mut line)` | Reading a line returns a `Result` and keeps the trailing newline (trim it yourself). |

## File I/O

See [`src/io_file.rs`](src/io_file.rs).

| C++ | Rust | Note |
|---|---|---|
| `std::ofstream` + `<<` | `std::fs::write(path, contents)` | One call for "write this whole string to this file." |
| `std::ifstream` + `>>` / `getline` | `std::fs::read_to_string(path)` | One call for "read the whole file into a `String`." |
| `std::fstream`, manual open/close | `std::fs::File` + `Read`/`Write` traits | For streaming instead of whole-file-at-once (`write_in_chunks`/`read_via_stream`); no manual close — dropped at end of scope. |

## Control flow

See [`src/control_flow.rs`](src/control_flow.rs).

| C++ | Rust | Note |
|---|---|---|
| `if` / `else` | `if` / `else` | Same, but Rust's `if` is also an expression (`let x = if cond { a } else { b };`). |
| `switch` | `match` | `match` is **exhaustive** — every enum variant needs an arm (or a `_` catch-all) — and it's an expression, not just a jump table over integers. |
| `for (int i = 0; i < n; i++)` | `for i in 0..n` | Range-based, no manual index bookkeeping. |
| `while` | `while` | Same. |
| `for (;;)` / `while (true)` | `loop` | An explicit infinite loop; `break value;` can return a value from it. |

## `enum`, `struct`+`impl`, and `mod`

See [`src/types.rs`](src/types.rs).

| C++ | Rust | Note |
|---|---|---|
| `enum` (plain integer tag) | `enum` | Rust enums are **tagged unions** — each variant can carry its own data, not just a name. |
| `class`/`struct` + methods | `struct` + `impl` block | The struct holds data; the `impl` block holds its methods. |
| `namespace` | `mod` | Groups related items under a path (`inventory::Item`). |
| base class + virtual methods (inheritance) | a `trait` implemented independently by unrelated structs | **Rust has no inheritance.** Shared behavior is expressed as a trait; a type "has" the behavior by implementing the trait, not by extending a base class. |

## Functions and closures (lambdas)

See [`src/functions_closures.rs`](src/functions_closures.rs).

| C++ | Rust | Note |
|---|---|---|
| free function | `fn` | Same idea. |
| `[](int x) { return x + 1; }` | `\|x\| x + 1` | Closure syntax; can be passed where a generic `Fn`/`FnMut`/`FnOnce` bound is expected. |
| `[&x]` / `[x]` / `[&]` / `[=]` capture lists | inferred from usage (`move` forces by-value, `make_adder`) | The compiler picks the least-restrictive capture mode the closure body needs; `move` is required when the closure must outlive the scope it was created in. |

## Generics (templates)

See [`src/generics.rs`](src/generics.rs).

| C++ | Rust | Note |
|---|---|---|
| `template <typename T> T largest(...)` | `fn largest<T: PartialOrd + Copy>(...)` | Both are monomorphized per concrete type — no runtime overhead either way. |
| SFINAE / duck typing, checked at instantiation | trait bounds (`T: PartialOrd`), checked at **definition** | A misuse of `T` inside the function body is a compile error where the function is *written*, not a cryptic error deep inside every call site that instantiates it. |

## Macros

See [`src/macros.rs`](src/macros.rs). Rust has no C-style textual preprocessor — no `#define`, no blind text substitution. Both macro families below expand to real Rust syntax that the compiler checks afterward.

| C++ | Rust | Note |
|---|---|---|
| `#define` object/function-like macro | a declarative macro (`macro_rules!`) | Pattern-matches on syntax (already-parsed expressions/statements), not text — `println!`, `format!`, `assert_eq!`, `vec!` are all examples you've already been using. |
| `#define SQUARE(x) x*x` breaking on `SQUARE(a + b)` | `$x:expr` captures the whole expression as one atomic unit | The classic macro-substitution bug can't happen — see `square!` in `macros.rs`. |
| variadic macros (`__VA_ARGS__`) | repetition (`$(...),*`) in a `macro_rules!` macro | Expands to individually type-checked expressions per argument, not one opaque token blob (`sum!` in `macros.rs`). |
| (no equivalent — C++ has no code-generation-from-shape mechanism) | a derive macro (`#[derive(...)]`) | Generates code (typically trait impls) from a struct/enum's shape. Already in use: `#[derive(Debug, thiserror::Error)]` in `error_handling.rs`. |
| `#ifdef` / `#if` | `#[cfg(...)]` | Evaluated against compile-time configuration (target OS, features, build profile) rather than preprocessor-defined tokens; an item whose `#[cfg(...)]` doesn't match is dropped before the compiler looks at it, same as `#ifdef`'d-out code. `#[cfg(test)]`, gating every test module in this crate, is this same mechanism. |

## Error handling (`try`/`catch`)

See [`src/error_handling.rs`](src/error_handling.rs). Rust has no exceptions — there's no `try`/`catch` to map to directly.

| C++ | Rust | Note |
|---|---|---|
| `throw` / `try` / `catch` for a recoverable error | `Result<T, E>` | The error is a value, not a control-flow jump. |
| rethrowing after a caught exception | the `?` operator | Propagates an `Err` up the call stack immediately — no unwinding machinery involved. |
| `std::optional<T>` | `Option<T>` | "present or absent," no error detail attached. |
| a small hand-rolled exception hierarchy | `#[derive(thiserror::Error)]` on your own enum | `#[error("...")]` generates `Display`; `#[from]` generates a `From` impl so `?` can convert into it automatically. |
| catching `std::exception` broadly, or throwing `std::runtime_error("...")` for a quick ad-hoc failure | `anyhow::Result<T>` + `.context(...)` | Accepts any error type via `?` without defining one yourself; `.context(...)` attaches a message, same job as a formatted `runtime_error`. |
| an uncaught exception reaching `std::terminate` | `panic!` | For violated invariants ("this should never happen"), not for conditions a caller is expected to handle. |
| `catch (...)` at a process/thread boundary (rare) | `std::panic::catch_unwind` | Exists for a boundary that must survive a panic in code it doesn't control (e.g. a thread pool worker) — **not** a general-purpose `catch`. Reaching for it as everyday error handling instead of `Result` is a misuse of the tool. |
