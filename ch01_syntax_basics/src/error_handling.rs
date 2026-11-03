//! Error handling — Rust has no exceptions, so there's no `try`/`catch`.
//!
//! Recoverable errors are values: `Result<T, E>` (and `Option<T>` when
//! there's no error detail to carry, just "absent"). The `?` operator
//! propagates an `Err`/`None` up the call stack — the ergonomic
//! replacement for `throw`ing and letting it unwind to a `catch`.
//! Unrecoverable errors use `panic!`, closer to an uncaught exception
//! reaching `std::terminate` than to something you're expected to catch.

use std::num::ParseIntError;
use std::panic;

/// `?` propagates the `Err` immediately, same effect as C++ code that
/// catches an exception only to immediately rethrow it — except here
/// there's no unwinding machinery involved, just an early `return Err(...)`.
pub fn parse_and_double(input: &str) -> Result<i32, ParseIntError> {
    let n: i32 = input.parse()?;
    Ok(n * 2)
}

/// A custom error type combining two distinct failure modes into one enum
/// — the Rust analog of a small exception hierarchy — with `thiserror`
/// deriving `Display`/`Error` and, via `#[from]`, a `From<ParseIntError>`
/// impl that makes `?` "just work" for the parse step below.
#[derive(Debug, thiserror::Error)]
pub enum CalculatorError {
    #[error("couldn't parse a number: {0}")]
    Parse(#[from] ParseIntError),
    #[error("division by zero")]
    DivideByZero,
}

pub fn divide(a: &str, b: &str) -> Result<i32, CalculatorError> {
    let a: i32 = a.parse()?; // ParseIntError auto-converts via #[from]
    let b: i32 = b.parse()?;
    if b == 0 {
        return Err(CalculatorError::DivideByZero);
    }
    Ok(a / b)
}

/// `anyhow` for ad-hoc error bubbling: reading a file (an `io::Error`) and
/// parsing its contents (a `ParseIntError`) are two unrelated error types,
/// but neither needs its own variant here — `anyhow::Result` (an alias for
/// `Result<T, anyhow::Error>`) accepts any `std::error::Error` via `?`,
/// and `.context(...)` attaches a human-readable explanation without
/// having to define a type for it, the way you might reach for
/// `std::runtime_error` with a formatted message in C++.
pub fn read_number_from_file(path: &std::path::Path) -> anyhow::Result<i32> {
    use anyhow::Context;

    let contents = std::fs::read_to_string(path)
        .with_context(|| format!("failed to read {}", path.display()))?;
    let n: i32 = contents
        .trim()
        .parse()
        .with_context(|| format!("{} did not contain a valid integer", path.display()))?;
    Ok(n)
}

/// Panics model a violated invariant ("this should never happen"), not a
/// value a caller is expected to handle — closer to a C++ `assert` than to
/// a recoverable error.
pub fn sqrt_of_non_negative(n: i32) -> f64 {
    if n < 0 {
        panic!("sqrt_of_non_negative called with a negative number: {n}");
    }
    (n as f64).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn question_mark_propagates_the_error() {
        assert_eq!(parse_and_double("21"), Ok(42));
        assert!(parse_and_double("not a number").is_err());
    }

    #[test]
    fn custom_error_type_distinguishes_failure_modes() {
        assert_eq!(divide("10", "2").unwrap(), 5);
        assert!(matches!(divide("x", "2"), Err(CalculatorError::Parse(_))));
        assert!(matches!(
            divide("10", "0"),
            Err(CalculatorError::DivideByZero)
        ));
        // thiserror generated a real Display impl from the #[error(...)] strings:
        assert_eq!(divide("10", "0").unwrap_err().to_string(), "division by zero");
    }

    #[test]
    fn anyhow_bubbles_up_an_io_error_with_context() {
        // No such file — the io::Error path.
        let path = std::env::temp_dir().join(format!(
            "ch01_syntax_basics_error_handling_missing_{}.txt",
            std::process::id()
        ));

        let err = read_number_from_file(&path).unwrap_err();
        assert!(err.to_string().contains("failed to read"));
    }

    #[test]
    fn anyhow_bubbles_up_a_parse_error_with_context() {
        let path = std::env::temp_dir().join(format!(
            "ch01_syntax_basics_error_handling_test_{}.txt",
            std::process::id()
        ));

        std::fs::write(&path, "42").unwrap();
        assert_eq!(read_number_from_file(&path).unwrap(), 42);

        // Same function, same return type, but now the ParseIntError path.
        std::fs::write(&path, "not a number").unwrap();
        let err = read_number_from_file(&path).unwrap_err();
        assert!(err.to_string().contains("did not contain a valid integer"));

        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn panic_models_an_invariant_not_a_recoverable_error() {
        assert_eq!(sqrt_of_non_negative(16), 4.0);
    }

    #[test]
    fn catch_unwind_can_catch_a_panic_but_is_not_a_general_catch() {
        // catch_unwind exists for boundaries that must survive a panic in
        // code they don't control (e.g. a thread pool worker) — not as a
        // general-purpose `catch`. Using it for everyday error handling
        // instead of `Result` is a misuse of the tool.
        //
        // This deliberately does NOT swap out the global panic hook to
        // silence the "thread panicked at..." message: that hook is
        // process-wide, and cargo runs tests concurrently by default, so
        // muting it here could swallow another test's genuine panic
        // output. The printed message below is expected and harmless.
        let result = panic::catch_unwind(|| sqrt_of_non_negative(-1));
        assert!(result.is_err());
    }
}
