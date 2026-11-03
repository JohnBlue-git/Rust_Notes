//! Cargo features — the analog of a CMake `option(WITH_EXTRA "..." ON)`
//! plus `#ifdef WITH_EXTRA`-guarded code, except the flag and the guarded
//! code both live in this same crate rather than split across
//! `CMakeLists.txt` and a `#define`.
//!
//! This crate's `Cargo.toml` declares `extra_greeting` as a feature and
//! enables it by default (`default = ["extra_greeting"]`), so plain
//! `cargo test` — no extra flags — exercises the enabled-feature path
//! below.

#[cfg(feature = "extra_greeting")]
pub fn greeting() -> &'static str {
    "Hello from ch02, with the extra_greeting feature enabled!"
}

#[cfg(not(feature = "extra_greeting"))]
pub fn greeting() -> &'static str {
    "Hello from ch02 (default greeting)."
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn feature_gated_greeting_reflects_the_default_feature_set() {
        assert_eq!(
            greeting(),
            "Hello from ch02, with the extra_greeting feature enabled!"
        );
    }
}
