//! Calling a real (small) C library through `bindgen`-generated
//! declarations. `build.rs` compiles `c/mathlib.c` with the `cc` crate and
//! runs `bindgen` over `c/mathlib.h`; the generated file is pulled into
//! `sys` below. Nothing in `sys` is hand-written — it's the same kind of
//! `extern "C"` block [`crate::raw_extern_c`] writes by hand, plus a
//! `#[repr(C)]` struct matching `mathlib_point`'s C layout.
//!
//! The public functions are the safe wrappers: each Rust signature
//! guarantees its C function's preconditions, so callers never write
//! `unsafe` themselves. That only works because both C functions are
//! defined for every input their Rust types allow (see `c/mathlib.h`).

mod sys {
    #![allow(non_camel_case_types)]
    include!(concat!(env!("OUT_DIR"), "/mathlib_bindings.rs"));
}

/// `None` if the sum overflows an `i32`.
pub fn sum(values: &[i32]) -> Option<i32> {
    let mut total = 0;
    // SAFETY: a slice is always `len()` initialized elements starting at
    // `as_ptr()`, and `&mut total` is a valid, writable int — exactly
    // mathlib_sum's documented preconditions.
    let fits = unsafe { sys::mathlib_sum(values.as_ptr(), values.len(), &mut total) };
    fits.then_some(total)
}

pub fn manhattan_distance(a: (i32, i32), b: (i32, i32)) -> i64 {
    let a = sys::mathlib_point { x: a.0, y: a.1 };
    let b = sys::mathlib_point { x: b.0, y: b.1 };
    // SAFETY: both structs are passed by value, and the C function is
    // defined for every pair of int coordinates.
    unsafe { sys::mathlib_manhattan_distance(a, b) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_a_slice_through_the_c_library() {
        assert_eq!(sum(&[1, 2, 3, 4]), Some(10));
        assert_eq!(sum(&[]), Some(0));
    }

    #[test]
    fn reports_overflow_instead_of_hitting_c_undefined_behavior() {
        assert_eq!(sum(&[i32::MAX, 1]), None);
        assert_eq!(sum(&[i32::MIN, -1]), None);
    }

    #[test]
    fn passes_a_repr_c_struct_by_value() {
        assert_eq!(manhattan_distance((1, 2), (4, -2)), 7);
    }

    #[test]
    fn distance_is_defined_for_extreme_coordinates() {
        assert_eq!(
            manhattan_distance((i32::MIN, i32::MIN), (i32::MAX, i32::MAX)),
            2 * (u32::MAX as i64)
        );
    }
}
