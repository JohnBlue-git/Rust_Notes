# ch03 — Standard Library: Collections and Iterators

`std::vector`/`map`/`unordered_map`/`set`/`deque`/`string` and the `<algorithm>`
functions built around them, mapped against their Rust equivalents. Each
section below has a runnable, tested example in `src/` — this README points
to it rather than repeating the code.

## Containers

See [`src/collections.rs`](src/collections.rs).

| C++ | Rust | Note |
|---|---|---|
| `std::vector<T>` | `Vec<T>` | Growable, contiguous, owned array. |
| `std::unordered_map<K, V>` | `HashMap<K, V>` | Hashed key-value store; iteration order is unspecified either way. |
| `std::map<K, V>` | `BTreeMap<K, V>` | Key-value store kept in sorted key order (a B-tree, not a red-black tree, but same ordering guarantee). |
| `std::unordered_set<T>` | `HashSet<T>` | Hashed set of unique values. |
| `std::set<T>` | `BTreeSet<T>` | Set kept in sorted order. |
| `std::deque<T>` | `VecDeque<T>` | Push/pop at both ends in O(1). |
| `std::string` | `String` | Already introduced in `ch00_syntax_basics` as an owned type; here it's used the way a container is — appended to and split back apart (`string_join_then_split`). |

## Iterator chaining

See [`src/iterators.rs`](src/iterators.rs). A chain like
`.iter().filter(...).map(...).collect()` is lazy — nothing runs until a
terminal call (`.collect()`, `.fold()`, `.find()`, `.for_each()`, ...) pulls
values through the whole pipeline in a single pass. There's no intermediate
container allocated between steps, unlike threading separate `<algorithm>`
calls through temporary vectors.

| C++ (`<algorithm>`) | Rust (iterator adaptor) | Note |
|---|---|---|
| `std::copy_if` + `std::transform` | `.iter().filter(...).map(...)` | Composed into one lazy pipeline (`filter_map_collect`). |
| `std::accumulate` | `.fold(...)` (or `.sum()` for the common case) | `sum_of_squares`. |
| `std::find_if` | `.find(...)` | `find_first_over`. |
| `std::sort` with a comparator | `.sort_by(...)` | `sorted_descending`. |
| `std::for_each` | `.for_each(...)` | `for_each_count`. |

## `.iter()` vs. `.into_iter()` vs. `.iter_mut()`

Also in [`src/iterators.rs`](src/iterators.rs).

| Call | Yields | C++ analog |
|---|---|---|
| `.iter()` | `&T` (borrowed) | ranging over `const std::vector<T>&` — the original collection is still usable afterwards (`sum_via_iter`). |
| `.iter_mut()` | `&mut T` (mutably borrowed) | `for (auto& x : v) x *= 2;` — modifies elements in place (`double_in_place`). |
| `.into_iter()` | `T` (owned) | `for (auto x : std::move(v))` — consumes the collection; the original binding is gone afterwards, proved by a `compile_fail` doctest on `into_owned_strings` rather than just asserted in prose. |
