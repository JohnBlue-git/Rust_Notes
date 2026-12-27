//! Iterator chaining — the idiomatic Rust replacement for `<algorithm>`
//! functions like `std::sort`, `std::find_if`, `std::transform`, and
//! `std::accumulate`. See the README's mapping table for the full picture.
//!
//! A chain like `.iter().filter(...).map(...)` builds up a lazy pipeline —
//! nothing runs until something pulls values through it (here, `.collect()`,
//! `.fold()`, or `.find()`). There's no intermediate `Vec` allocated between
//! each step, unlike chaining separate `<algorithm>` calls through temporary
//! containers.

/// `std::copy_if` + `std::transform`, chained lazily into one pass.
pub fn filter_map_collect(values: &[i32]) -> Vec<i32> {
    values
        .iter()
        .filter(|&&v| v % 2 == 0)
        .map(|&v| v * v)
        .collect()
}

/// `std::accumulate` — folding a sequence down to one value.
pub fn sum_of_squares(values: &[i32]) -> i32 {
    values.iter().map(|&v| v * v).fold(0, |acc, v| acc + v)
}

/// `std::find_if`.
pub fn find_first_over(values: &[i32], threshold: i32) -> Option<i32> {
    values.iter().copied().find(|&v| v > threshold)
}

/// `std::sort` with a custom comparator.
pub fn sorted_descending(values: &[i32]) -> Vec<i32> {
    let mut sorted = values.to_vec();
    sorted.sort_by(|a, b| b.cmp(a));
    sorted
}

/// `.iter()` borrows each element (`&i32`) without taking ownership of the
/// slice — like ranging over `const std::vector<int>&`. `values` is still
/// usable by the caller after this returns.
pub fn sum_via_iter(values: &[i32]) -> i32 {
    values.iter().sum()
}

/// `.iter_mut()` borrows each element mutably, letting you modify in place
/// — like `for (auto& x : v) x *= 2;`.
pub fn double_in_place(values: &mut [i32]) {
    for value in values.iter_mut() {
        *value *= 2;
    }
}

/// `.into_iter()` consumes the `Vec`, yielding owned `i32` values instead of
/// borrowed ones — like `for (auto x : std::move(v))`. Ownership of the
/// argument transfers in, so the caller's binding is gone afterwards, not
/// just conceptually but as a compiler-enforced fact:
///
/// ```compile_fail
/// # use ch03_stdlib_collections::iterators::into_owned_strings;
/// let values = vec![1, 2, 3];
/// let _owned = into_owned_strings(values);
/// println!("{:?}", values); // error[E0382]: use of moved value: `values`
/// ```
pub fn into_owned_strings(values: Vec<i32>) -> Vec<String> {
    values.into_iter().map(|v| v.to_string()).collect()
}

/// `std::for_each` — side-effecting iteration instead of collecting a
/// result.
pub fn for_each_count(values: &[i32]) -> usize {
    let mut count = 0;
    values.iter().for_each(|_| count += 1);
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_and_squares_even_values() {
        assert_eq!(filter_map_collect(&[1, 2, 3, 4, 5, 6]), vec![4, 16, 36]);
    }

    #[test]
    fn sums_squares() {
        assert_eq!(sum_of_squares(&[1, 2, 3]), 14);
    }

    #[test]
    fn finds_first_value_over_threshold() {
        assert_eq!(find_first_over(&[1, 5, 9, 3], 4), Some(5));
        assert_eq!(find_first_over(&[1, 2, 3], 10), None);
    }

    #[test]
    fn sorts_descending() {
        assert_eq!(sorted_descending(&[3, 1, 4, 1, 5]), vec![5, 4, 3, 1, 1]);
    }

    #[test]
    fn iter_borrows_without_consuming() {
        let values = vec![1, 2, 3];
        assert_eq!(sum_via_iter(&values), 6);
        // `values` is still usable here — `.iter()` only borrowed it.
        assert_eq!(values.len(), 3);
    }

    #[test]
    fn iter_mut_mutates_in_place() {
        let mut values = vec![1, 2, 3];
        double_in_place(&mut values);
        assert_eq!(values, vec![2, 4, 6]);
    }

    #[test]
    fn into_iter_yields_owned_values() {
        let values = vec![1, 2, 3];
        assert_eq!(
            into_owned_strings(values),
            vec!["1".to_string(), "2".to_string(), "3".to_string()]
        );
    }

    #[test]
    fn for_each_counts_elements() {
        assert_eq!(for_each_count(&[1, 2, 3, 4]), 4);
    }
}
