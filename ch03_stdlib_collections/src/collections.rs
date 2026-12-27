//! Containers mapping to `std::vector`/`map`/`unordered_map`/`set`/`deque`/
//! `string` — see the README's mapping table for the full picture. Each
//! function here is a small, runnable example of the Rust side, not a
//! re-explanation of the C++ side.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};

/// `std::vector<int>` — a growable, contiguous, owned array.
pub fn vec_push_and_sum(values: &[i32]) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    for &value in values {
        v.push(value);
    }
    v.iter().sum()
}

/// `std::unordered_map<K, V>` — hashed, unordered key-value store.
pub fn hashmap_word_counts(text: &str) -> HashMap<&str, usize> {
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
}

/// `std::map<K, V>` — a key-value store kept in sorted key order, unlike
/// `HashMap`'s unspecified iteration order.
pub fn btreemap_sorted_by_key(pairs: Vec<(i32, &str)>) -> Vec<(i32, &str)> {
    let map: BTreeMap<i32, &str> = pairs.into_iter().collect();
    map.into_iter().collect()
}

/// `std::unordered_set<T>` — hashed set of unique values.
pub fn hashset_unique_count(values: &[i32]) -> usize {
    let set: HashSet<i32> = values.iter().copied().collect();
    set.len()
}

/// `std::set<T>` — a set kept in sorted order, unlike `HashSet`'s
/// unspecified iteration order.
pub fn btreeset_sorted_unique(values: &[i32]) -> Vec<i32> {
    let set: BTreeSet<i32> = values.iter().copied().collect();
    set.into_iter().collect()
}

/// `std::deque<T>` — push/pop at both ends.
pub fn vecdeque_odds_front_evens_back(values: &[i32]) -> VecDeque<i32> {
    let mut deque: VecDeque<i32> = VecDeque::new();
    for &value in values {
        if value % 2 == 0 {
            deque.push_back(value);
        } else {
            deque.push_front(value);
        }
    }
    deque
}

/// `std::string` used as a growable text buffer — beyond the basic
/// ownership story already covered in `ch00_syntax_basics`, this is the
/// "operate on it like a collection" side: appending, then splitting
/// back into owned pieces.
pub fn string_join_then_split(words: &[&str]) -> Vec<String> {
    let mut joined = String::new();
    for (i, word) in words.iter().enumerate() {
        if i > 0 {
            joined.push(' ');
        }
        joined.push_str(word);
    }
    joined.split_whitespace().map(String::from).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vec_sums_pushed_values() {
        assert_eq!(vec_push_and_sum(&[1, 2, 3, 4]), 10);
    }

    #[test]
    fn hashmap_counts_words() {
        let counts = hashmap_word_counts("a b a c b a");
        assert_eq!(counts.get("a"), Some(&3));
        assert_eq!(counts.get("b"), Some(&2));
        assert_eq!(counts.get("c"), Some(&1));
    }

    #[test]
    fn btreemap_iterates_in_key_order() {
        let pairs = vec![(3, "three"), (1, "one"), (2, "two")];
        assert_eq!(
            btreemap_sorted_by_key(pairs),
            vec![(1, "one"), (2, "two"), (3, "three")]
        );
    }

    #[test]
    fn hashset_dedupes_values() {
        assert_eq!(hashset_unique_count(&[1, 2, 2, 3, 3, 3]), 3);
    }

    #[test]
    fn btreeset_dedupes_and_sorts() {
        assert_eq!(btreeset_sorted_unique(&[3, 1, 2, 1, 3]), vec![1, 2, 3]);
    }

    #[test]
    fn vecdeque_pushes_to_both_ends() {
        // odds pushed to the front (in reverse encounter order), evens to the back.
        assert_eq!(
            vecdeque_odds_front_evens_back(&[1, 2, 3, 4]),
            VecDeque::from(vec![3, 1, 2, 4])
        );
    }

    #[test]
    fn string_join_then_split_round_trips_words() {
        assert_eq!(
            string_join_then_split(&["hello", "rust", "world"]),
            vec!["hello".to_string(), "rust".to_string(), "world".to_string()]
        );
    }
}
