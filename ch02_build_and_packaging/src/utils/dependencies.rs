//! A registry dependency, declared in this crate's own `Cargo.toml`
//! (`anyhow = "1"`) — the direct analog of `find_package(...)` +
//! `target_link_libraries(mytarget PRIVATE ...)`, minus the separate
//! find-then-link steps. `anyhow` is already familiar from
//! `ch01_syntax_basics`; the point here isn't a new crate to learn, it's
//! that *this* crate has its own real dependency declaration and usage,
//! not just a pointer at another one.

use anyhow::Context;

pub fn parse_positive_number(input: &str) -> anyhow::Result<u32> {
    input
        .trim()
        .parse::<u32>()
        .with_context(|| format!("{input:?} is not a valid positive number"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_valid_number() {
        assert_eq!(parse_positive_number("42").unwrap(), 42);
    }

    #[test]
    fn rejects_an_invalid_number() {
        let err = parse_positive_number("not a number").unwrap_err();
        assert!(err.to_string().contains("not a valid positive number"));
    }
}
