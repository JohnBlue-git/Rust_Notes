//! Generics with trait bounds — the equivalent of C++ templates.
//!
//! Both are compiled per concrete type used (monomorphization), so there's
//! no runtime overhead either way. The key difference: a C++ template's
//! body is only checked once it's instantiated with a concrete type (so a
//! bad call can fail deep inside the template, often with a long error).
//! A Rust generic's trait bounds (`T: PartialOrd`) are checked against the
//! function body at its *definition*, so the compiler catches a
//! misuse at the definition site, and every call site just needs to
//! satisfy the bound.

/// Works for any `T` that supports `>` (`PartialOrd`) — checked once, here,
/// not separately at every call site.
pub fn largest<T: PartialOrd + Copy>(items: &[T]) -> T {
    let mut largest = items[0];
    for &item in items {
        if item > largest {
            largest = item;
        }
    }
    largest
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn works_for_integers() {
        assert_eq!(largest(&[3, 7, 2, 9, 4]), 9);
    }

    #[test]
    fn works_for_floats_via_the_same_definition() {
        assert_eq!(largest(&[3.5, 1.2, 9.9, 4.0]), 9.9);
    }
}
