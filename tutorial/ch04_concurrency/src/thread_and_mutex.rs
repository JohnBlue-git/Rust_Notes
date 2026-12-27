//! `std::thread` + `std::mutex`, mapped to `std::thread::spawn` + `Mutex<T>`
//! — plus `Arc<T>` for sharing ownership of that mutex across threads.
//!
//! One difference worth calling out: a Rust `Mutex<T>` owns the data it
//! protects (`Mutex<usize>`, not `Mutex` sitting next to a `usize`), so
//! there's no separate variable you could forget to lock before touching —
//! the only way to reach the `usize` is through `.lock()`.

use std::sync::{Arc, Mutex};
use std::thread;

/// Spawns `thread_count` threads, each incrementing a `Mutex`-guarded
/// counter `increments_per_thread` times, then returns the final value —
/// the same shape as C++ threads racing to lock a `std::mutex` around a
/// shared counter.
///
/// Sharing the `Mutex` across threads needs `Arc<T>` (atomically
/// reference-counted, the closer analog to `std::shared_ptr`) rather than
/// `Rc<T>` (Rust's cheaper, single-threaded shared-ownership type) —
/// `Rc<T>` doesn't implement `Send`, so the compiler itself rejects moving
/// one into another thread. Not a race caught at runtime: a program that
/// never compiles.
///
/// ```compile_fail
/// use std::rc::Rc;
/// use std::thread;
///
/// let shared = Rc::new(0);
/// let handle = thread::spawn(move || {
///     println!("{shared}");
/// });
/// handle.join().unwrap();
/// // error[E0277]: `Rc<i32>` cannot be sent between threads safely
/// ```
pub fn increment_counter_with_threads(thread_count: usize, increments_per_thread: usize) -> usize {
    let counter = Arc::new(Mutex::new(0usize));

    let handles: Vec<_> = (0..thread_count)
        .map(|_| {
            let counter = Arc::clone(&counter);
            thread::spawn(move || {
                for _ in 0..increments_per_thread {
                    let mut guard = counter.lock().unwrap();
                    *guard += 1;
                }
            })
        })
        .collect();

    for handle in handles {
        handle.join().unwrap();
    }

    let final_value = *counter.lock().unwrap();
    final_value
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn threads_synchronize_through_a_mutex() {
        assert_eq!(increment_counter_with_threads(8, 1_000), 8_000);
    }
}
