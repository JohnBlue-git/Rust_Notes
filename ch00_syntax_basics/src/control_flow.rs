//! Control flow: `if`/`else`, `match` in place of `switch`, and loops.
//!
//! `match` differs from `switch` in two important ways: it's exhaustive
//! (the compiler rejects a `match` on an enum that doesn't cover every
//! variant, unless a `_` catch-all is present) and it's an expression
//! (it produces a value), not just a jump table over integers.

pub enum TrafficLight {
    Red,
    Yellow,
    Green,
}

/// `match` on an enum is exhaustive — adding a new `TrafficLight` variant
/// without a matching arm here would be a compile error, not a runtime bug.
pub fn action_for_light(light: &TrafficLight) -> &'static str {
    match light {
        TrafficLight::Red => "stop",
        TrafficLight::Yellow => "slow down",
        TrafficLight::Green => "go",
    }
}

/// `if`/`else` as an expression (no ternary operator needed in Rust).
pub fn classify(n: i32) -> &'static str {
    if n < 0 {
        "negative"
    } else if n == 0 {
        "zero"
    } else {
        "positive"
    }
}

/// `for` over a range, like a C++ range-based `for` over indices.
pub fn sum_up_to(n: u32) -> u32 {
    let mut total = 0;
    for i in 1..=n {
        total += i;
    }
    total
}

/// `while`, same as C++.
pub fn first_power_of_two_at_least(min: u32) -> u32 {
    let mut value = 1;
    while value < min {
        value *= 2;
    }
    value
}

/// `loop` is an explicit infinite loop with `break` (optionally returning a
/// value from `break`), used where C++ would write `for (;;)` or `while (true)`.
pub fn first_even_starting_from(start: u32) -> u32 {
    let mut n = start;
    loop {
        if n % 2 == 0 {
            break n;
        }
        n += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn match_is_exhaustive_over_enum_variants() {
        assert_eq!(action_for_light(&TrafficLight::Red), "stop");
        assert_eq!(action_for_light(&TrafficLight::Yellow), "slow down");
        assert_eq!(action_for_light(&TrafficLight::Green), "go");
    }

    #[test]
    fn if_else_as_expression() {
        assert_eq!(classify(-1), "negative");
        assert_eq!(classify(0), "zero");
        assert_eq!(classify(1), "positive");
    }

    #[test]
    fn for_loop_sums_range() {
        assert_eq!(sum_up_to(5), 15);
    }

    #[test]
    fn while_loop_finds_power_of_two() {
        assert_eq!(first_power_of_two_at_least(10), 16);
    }

    #[test]
    fn loop_breaks_with_value() {
        assert_eq!(first_even_starting_from(7), 8);
    }
}
