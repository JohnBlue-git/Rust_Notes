# 05 — ch03_stdlib_collections

**What to build:** The standard-library topic crate — container/algorithm mapping table plus the iterator-chaining paradigm that idiomatic Rust code actually uses.

**Blocked by:** 01

**Status:** ready-for-agent

- [x] `ch03_stdlib_collections` crate added to the workspace members
- [x] README contains a mapping table from `std::vector`/`map`/`unordered_map`/`set`/`deque`/`string` and common `<algorithm>` functions (`sort`, `find`, `transform`, `accumulate`, `for_each`) to their Rust equivalents
- [x] A dedicated section and example demonstrate lazy iterator chaining (`.iter().filter().map().collect()`-style)
- [x] Example/tests demonstrate the difference between `.iter()`, `.into_iter()`, and `.iter_mut()`
- [x] A test asserts the result of at least one iterator chain
- [x] `cargo test --workspace` passes with this crate included

## Comments

Implemented as two modules: `collections.rs` (`Vec`/`HashMap`/`BTreeMap`/`HashSet`/`BTreeSet`/`VecDeque`/`String`, one function each, mirroring the README's container mapping table) and `iterators.rs` (the `<algorithm>`-to-iterator-adaptor mapping: `filter`+`map`+`collect`, `fold`/`sum`, `find`, `sort_by`, `for_each`).

`.iter()` vs `.iter_mut()` vs `.into_iter()` is demonstrated with three separate functions/tests (`sum_via_iter` borrows, `double_in_place` mutably borrows, `into_owned_strings` consumes), plus a `compile_fail` doctest on `into_owned_strings` proving the consuming case at compile time — the same pattern ch01/ch02 used for ownership/visibility boundaries, since a plain in-crate `#[test]` can't prove a move actually happened, only a doctest depending on the crate as external code can.

15 unit tests + 1 doctest, all passing; `cargo build --workspace` warning-free; `./verify.sh` green.

Code review (Standards + Spec axes): no findings on either axis — all mapping-table entries have owned, tested code (no ticket-04-style gaps), the iter/iter_mut/into_iter distinction is observable and not just asserted in prose, and no test-isolation hazards (global mutable state, env leakage) recur from prior tickets. Done.
