//! `std::atomic<T>`, mapped to Rust's `std::sync::atomic` types
//! (`AtomicUsize`, `AtomicBool`, `AtomicI32`, ...) — one dedicated type per
//! width/kind, rather than a single template. Lock-free: no `Mutex` guard
//! to acquire, just an atomic read-modify-write instruction with an
//! explicit memory `Ordering` (the same concept as C++'s
//! `std::memory_order`).

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;

/// Same shape as [`thread_and_mutex::increment_counter_with_threads`], but
/// with an `AtomicUsize` and `fetch_add` instead of a `Mutex`-guarded
/// `usize` — no lock to acquire, just an atomic increment.
///
/// [`thread_and_mutex::increment_counter_with_threads`]: crate::thread_and_mutex::increment_counter_with_threads
pub fn increment_counter_with_atomics(thread_count: usize, increments_per_thread: usize) -> usize {
    let counter = Arc::new(AtomicUsize::new(0));

    let handles: Vec<_> = (0..thread_count)
        .map(|_| {
            let counter = Arc::clone(&counter);
            thread::spawn(move || {
                for _ in 0..increments_per_thread {
                    counter.fetch_add(1, Ordering::SeqCst);
                }
            })
        })
        .collect();

    for handle in handles {
        handle.join().unwrap();
    }

    counter.load(Ordering::SeqCst)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn threads_synchronize_through_an_atomic() {
        assert_eq!(increment_counter_with_atomics(8, 1_000), 8_000);
    }
}
