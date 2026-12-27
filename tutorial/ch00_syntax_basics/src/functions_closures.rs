//! Functions and closures (lambdas).
//!
//! A plain `fn` is the equivalent of a free function. A closure is Rust's
//! lambda — `|x| x + 1` versus `[](int x) { return x + 1; }` — and, like a
//! C++ lambda, it can capture its environment. The capture mode is
//! inferred from how the closure's body uses the variable (by reference,
//! by mutable reference, or by move) rather than written explicitly at the
//! call site, though `move` can force capture-by-value.

/// A plain function, taking a closure as a parameter — analogous to a C++
/// function taking a `std::function<int(int)>` or a template + lambda.
pub fn apply_twice(f: impl Fn(i32) -> i32, x: i32) -> i32 {
    f(f(x))
}

/// Closures capturing their environment by reference.
pub fn count_matching(items: &[i32], threshold: i32) -> usize {
    items.iter().filter(|&&item| item > threshold).count()
}

/// A closure that captures and mutates a variable from its environment
/// (`FnMut`), analogous to a mutable-capturing C++ lambda.
pub fn running_total(values: &[i32]) -> Vec<i32> {
    let mut total = 0;
    let mut push_running_total = |v: i32| {
        total += v;
        total
    };
    values.iter().map(|&v| push_running_total(v)).collect()
}

/// `move` forces capture-by-value even though the closure body only reads
/// `amount`. It's required here because the closure outlives this
/// function's own stack frame — analogous to a C++ `[amount]` (by-value)
/// capture used so a returned lambda doesn't dangle-reference a local.
pub fn make_adder(amount: i32) -> impl Fn(i32) -> i32 {
    move |x| x + amount
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn function_accepts_closure_parameter() {
        assert_eq!(apply_twice(|x| x + 3, 1), 7);
    }

    #[test]
    fn closure_captures_by_reference() {
        assert_eq!(count_matching(&[1, 5, 10, 2, 8], 4), 3);
    }

    #[test]
    fn closure_captures_by_mutable_reference() {
        assert_eq!(running_total(&[1, 2, 3]), vec![1, 3, 6]);
    }

    #[test]
    fn move_closure_owns_its_capture_after_the_function_returns() {
        let add_five = make_adder(5);
        assert_eq!(add_five(10), 15);
    }
}
