# 03 — ch01_syntax_basics: error handling

**What to build:** Extend the syntax-basics crate with the try/catch → Result/Option/panic mapping, including the idiomatic real-world crates for error handling.

**Blocked by:** 02

**Status:** ready-for-agent

- [x] README gains a mapping-table section for `try`/`catch`/exceptions → `Result`/`Option`/`panic!`/`catch_unwind`
- [x] Example code demonstrates the `?` operator propagating an error up the call stack
- [x] Example code demonstrates a custom error type using `thiserror`
- [x] Example code demonstrates `anyhow` for ad-hoc error bubbling
- [x] README notes when `panic!`/`catch_unwind` is (and mostly isn't) the right tool
- [x] `cargo test --workspace` passes with these additions

## Comments

Added `src/error_handling.rs`: `parse_and_double` (plain `?` propagation), `CalculatorError` (`thiserror`-derived enum combining a parse failure and a divide-by-zero into one type, `#[from]` enabling `?` conversion), `read_number_from_file` (`anyhow::Result` + `.context(...)` bubbling an `io::Error` and a `ParseIntError` through the same `?` without a custom type), and `sqrt_of_non_negative` + a `catch_unwind` test demonstrating panics model invariants, not recoverable errors.

Code review (Standards + Spec axes): Standards flagged the `catch_unwind` test's global panic-hook swap as a process-wide-state test-isolation hazard under concurrent test runs — removed it (cargo's own output capturing already keeps passing-test output quiet). Spec found the anyhow test only exercised the `ParseIntError` path despite claiming to bubble two unrelated error types — split into two tests, one per error path (missing file → `io::Error`, invalid contents → `ParseIntError`). 6 tests in this module now, 31 total in the crate; `./verify.sh` green. Done.
