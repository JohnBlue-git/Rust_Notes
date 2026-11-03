# 06 — ch04_concurrency

**What to build:** The concurrency topic crate — direct mappings for the primitives that exist in both languages, and an explicit note about the one that doesn't.

**Blocked by:** 01

**Status:** ready-for-agent

- [x] `ch04_concurrency` crate added to the workspace members
- [x] README contains a mapping table: `std::thread`/`mutex`/`atomic`/`condition_variable`/`shared_mutex` → `std::thread`/`Mutex`/`atomic::*`/`Condvar`/`RwLock`, plus `Arc` for shared ownership across threads
- [x] README explicitly states Rust's std has no semaphore equivalent, with a one-line pointer to `tokio::sync::Semaphore` for async contexts — no semaphore example is implemented
- [x] A test demonstrates multiple threads correctly synchronizing access to shared state (e.g. a counter guarded by `Mutex`, or an atomic counter) and asserts the final value
- [x] `cargo test --workspace` passes with this crate included

## Comments

Implemented as four modules: `thread_and_mutex.rs` (`Arc<Mutex<usize>>` counter incremented by 8 threads x 1,000, asserted equal to 8,000), `atomic.rs` (same shape with `AtomicUsize`/`fetch_add` instead of a lock), `condvar.rs` (`Condvar`+`Mutex<Option<u32>>` wait/notify handshake, asserting the value the other thread computed), and `rwlock.rs` (`RwLock`, one writer then several concurrent readers, asserting every reader saw the written value).

The "ownership + `Arc` prevent data races at compile time" user story is proven, not just asserted in prose, by a `compile_fail` doctest on `increment_counter_with_threads` showing `Rc<i32>` (not `Send`) is rejected by the compiler when moved into `thread::spawn` — the same pattern ch01-ch03 used for ownership/visibility/move boundaries.

No semaphore example implemented, per spec's Out of Scope; README states this explicitly with a pointer to `tokio::sync::Semaphore`.

4 unit tests + 1 doctest, all passing; `cargo build --workspace` warning-free; `./verify.sh` green.

Code review (Standards + Spec axes): no findings on either axis. Standards confirmed all four synchronization tests are genuinely deterministic (no scheduling-order assumptions, condvar waiter guards against spurious wakeups, rwlock's write happens-before its readers are spawned) and the compile_fail doctest is a real compiler error, not just asserted. Spec confirmed every mapping-table row has owned/tested backing code (no ticket-04-style gap) and the semaphore is absent from the crate entirely, matching Out of Scope. Done.
