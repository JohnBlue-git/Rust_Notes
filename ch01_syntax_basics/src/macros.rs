//! Macros — Rust has no C-style textual preprocessor at all. In its
//! place: declarative macros (`macro_rules!`, pattern-matching on
//! syntax) and procedural macros (derive/attribute/function-like, more
//! powerful, written as a separate crate). Both expand to real Rust
//! syntax the compiler checks afterward — nothing here is blind text
//! substitution, so the classic `#define SQUARE(x) x*x` breaking on
//! `SQUARE(a + b)` bug just can't happen.
//!
//! You've already been using declarative macros throughout this crate
//! without it being called out: `println!`, `format!`, `assert_eq!`,
//! `vec!` are all `macro_rules!` macros. You've also already seen a
//! derive macro: `#[derive(Debug, thiserror::Error)]` in
//! `error_handling.rs` generates `Display`/`Error` impls from the enum's
//! shape, the same job C++ has no macro-based answer for at all.

/// `$x:expr` captures its argument as a single, already-parsed
/// expression node — not raw text — so it's substituted as one atomic
/// unit everywhere it's used. A C `#define SQUARE(x) x*x` expands
/// `SQUARE(2 + 1)` to `2 + 1*2 + 1` (= 5, not 9) because it's blind text
/// substitution; this can't happen here.
#[allow(unused_macros)] // only used in this module's tests, below
macro_rules! square {
    ($x:expr) => {
        ($x) * ($x)
    };
}

/// Repetition (`$(...),*`) lets a macro accept a variable number of
/// arguments and expand code for each one — Rust's answer to C's
/// variadic macros (`__VA_ARGS__`), but expanding to individually
/// type-checked expressions instead of a single opaque token blob.
#[allow(unused_macros)] // only used in this module's tests, below
macro_rules! sum {
    ($($x:expr),*) => {
        0 $(+ $x)*
    };
}

/// `#[cfg(...)]` is Rust's answer to `#ifdef`/`#if` — evaluated against
/// compile-time configuration (target OS, enabled features, build
/// profile, ...) rather than preprocessor-defined text tokens. An item
/// whose `#[cfg(...)]` doesn't match is dropped before the compiler even
/// looks at its syntax, the same way code inside a false `#ifdef` never
/// reaches the compiler either. `#[cfg(test)]`, gating every test module
/// in this crate, is this same mechanism.
#[cfg(debug_assertions)]
pub fn build_kind() -> &'static str {
    "debug"
}

#[cfg(not(debug_assertions))]
pub fn build_kind() -> &'static str {
    "release"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn declarative_macro_avoids_the_classic_text_substitution_bug() {
        assert_eq!(square!(3), 9);
        assert_eq!(square!(2 + 1), 9); // would be 5 with naive text substitution
    }

    #[test]
    fn repetition_handles_a_variable_number_of_arguments() {
        assert_eq!(sum!(1, 2, 3), 6);
        assert_eq!(sum!(), 0);
    }

    #[test]
    fn cfg_selects_the_build_kind_matching_this_build_profile() {
        // Checked against cfg!(debug_assertions) itself, not a hardcoded
        // "debug", so this holds under `cargo test --release` too — not
        // just under the dev/test profile this crate's own verify.sh uses.
        let expected = if cfg!(debug_assertions) { "debug" } else { "release" };
        assert_eq!(build_kind(), expected);
    }
}
