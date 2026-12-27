# ch01 — OOP and Functional Programming

Rust has no classes or inheritance, but it supports object-oriented design
through structs, methods, traits, and composition. It also has first-class
functions, closures, and lazy iterator adapters. This chapter builds on
[`ch00_syntax_basics`](../ch00_syntax_basics/README.md): the earlier chapter
introduces the syntax; this one compares the larger design patterns with C++.
Each section links to tested source instead of duplicating the implementation.

## Structs, methods, traits, and composition

See [`src/oop.rs`](src/oop.rs).

| C++ | Rust | Note |
|---|---|---|
| `class Rectangle { double width; ... };` | `struct Rectangle { width: f64, ... }` plus an `impl` block | Data and methods are separate declarations. Fields are private by default; privacy is module-based, not per-member access labels. |
| `double area() const` | `fn area(&self) -> f64` | `&self` borrows the receiver immutably. `&mut self` borrows it mutably; `self` consumes it. |
| abstract base class with a pure virtual method | `trait Shape { fn area(&self) -> f64; }` | A trait defines behavior independently of the implementing type. There is no base-class constructor or inherited state. |
| `std::unique_ptr<Base>` / virtual dispatch | `Box<dyn Shape>` | A trait object is dynamically dispatched. `impl Shape` or a generic `T: Shape` usually uses static dispatch. |
| inheritance (`class Circle : Shape`) | composition and trait implementations | A type implements a trait without extending another type. `NamedShape` owns a boxed shape and delegates behavior to it. |
| `std::variant` / tagged union | `enum` | For a closed set of alternatives, an enum is often simpler than a trait object; see [`ch00_syntax_basics`](../ch00_syntax_basics/README.md). |

`areas` accepts trait objects so heterogeneous shapes can share one
collection. `NamedShape` demonstrates composition. Rust's ownership system
also makes the lifetime of the contained value explicit: `Box<dyn Shape>`
owns it, while `&dyn Shape` borrows it.

## Functions, closures, and iterator pipelines

See [`src/functional.rs`](src/functional.rs).

| C++ | Rust | Note |
|---|---|---|
| function pointer / `std::function<R(Args...)>` | `fn(Args) -> R` or a generic `Fn`/`FnMut`/`FnOnce` bound | Closure types are anonymous compiler-generated types; generic bounds avoid type-erasure overhead. |
| lambda with capture list `[factor](int x) { ... }` | `move \|x\| factor * x` | Captures are inferred from use; `move` transfers or copies captured values into the closure. |
| `std::transform` + `std::copy_if` | `.iter().map(...).filter(...).collect()` | Iterator adapters are lazy until a terminal operation such as `collect` or `sum` consumes them. |
| `std::accumulate` | `.fold(...)` or `.sum()` | Iterator pipelines compose without intermediate collections. |
| a mutable lambda with `mutable` | `FnMut` closure | The trait bound says the closure may mutate its captured environment. `FnOnce` may consume it. |

`even_squares` borrows its input, maps each item, filters the transformed
values, and collects a new vector. Rust does not mutate the source collection
unless the code explicitly asks for mutable access.

## When to use each style

Object-oriented design is useful when behavior belongs naturally with a
value or when a small trait decouples a caller from concrete implementations.
Functional transformations are useful for expressing data-flow without
manual indexing. Neither requires building a deep hierarchy: Rust code
commonly uses plain structs, enums, free functions, and small traits together.

Run this chapter's tests with
`./docker/run.sh test tutorial/ch01_oop_functional/src/lib.rs`; run the full tutorial
with `./docker/verify.sh`.
