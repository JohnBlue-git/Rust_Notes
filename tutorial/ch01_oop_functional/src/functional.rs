//! Closures and iterator transformations, with the input borrowed rather
//! than consumed.

pub fn even_squares(values: &[i32]) -> Vec<i32> {
    values
        .iter()
        .map(|value| value * value)
        .filter(|square| square % 2 == 0)
        .collect()
}

pub fn make_multiplier(factor: i32) -> impl Fn(i32) -> i32 {
    move |value| factor * value
}

pub fn map<T, U, F>(values: &[T], mut transform: F) -> Vec<U>
where
    F: FnMut(&T) -> U,
{
    values.iter().map(&mut transform).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn iterator_chain_transforms_without_mutating_the_input() {
        let values = [1, 2, 3, 4];

        assert_eq!(even_squares(&values), [4, 16]);
        assert_eq!(values, [1, 2, 3, 4]);
    }

    #[test]
    fn closure_owns_its_captured_factor() {
        let triple = make_multiplier(3);

        assert_eq!(triple(7), 21);
    }

    #[test]
    fn generic_map_accepts_a_closure() {
        assert_eq!(map(&[1, 2, 3], |value| value.to_string()), ["1", "2", "3"]);
    }
}
