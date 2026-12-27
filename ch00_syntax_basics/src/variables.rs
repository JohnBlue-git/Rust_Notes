//! Variables, types, and default immutability.
//!
//! C++ variables are mutable by default (`int x = 5;`). Rust variables are
//! immutable by default (`let x = 5;`); `mut` opts into mutability instead
//! of opting out of it.

/// Would not compile without `mut`: `count += 1` mutates a binding.
pub fn count_up_to(n: u32) -> u32 {
    let mut count = 0;
    while count < n {
        count += 1;
    }
    count
}

/// Rust's `let` can rebind a name to a new value/type — "shadowing" — which
/// is distinct from mutation and doesn't require `mut`.
pub fn parse_and_double(input: &str) -> Option<i32> {
    let input = input.trim(); // shadows the &str parameter with a trimmed &str
    let input: i32 = input.parse().ok()?; // shadows again, changing type
    Some(input * 2)
}

/// A binding declared inside a `{ }` block only exists until that block
/// ends — the same block-scoping rule C++ has. Using it afterward is a
/// compile error, not "whatever garbage was left on the stack":
///
/// ```compile_fail
/// {
///     let x = 5;
/// }
/// println!("{x}"); // `x` only existed inside the block above
/// ```
///
/// Shadowing inside a nested block is scoped the same way: it shadows
/// only until the block ends, and never touches the outer binding of the
/// same name — two separate bindings, not one being reassigned.
pub fn nested_scope_shadowing_does_not_leak_out(x: i32) -> (i32, i32) {
    let doubled_inside_block;
    {
        let x = x * 2; // shadows the parameter, but only inside this block
        doubled_inside_block = x;
    } // the inner `x` goes out of scope here; the outer `x` was never touched
    (doubled_inside_block, x)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mutation_requires_mut() {
        assert_eq!(count_up_to(5), 5);
    }

    #[test]
    fn shadowing_changes_type() {
        assert_eq!(parse_and_double("  21  "), Some(42));
        assert_eq!(parse_and_double("not a number"), None);
    }

    #[test]
    fn shadowing_in_a_nested_block_does_not_affect_the_outer_binding() {
        assert_eq!(nested_scope_shadowing_does_not_leak_out(5), (10, 5));
    }
}
