//! `std::shared_mutex`, mapped to `RwLock<T>` — `.read()` for a shared
//! (non-exclusive) borrow, several of which can be held concurrently, and
//! `.write()` for an exclusive borrow, the same distinction as
//! `shared_mutex::lock_shared()` vs. `lock()`.

use std::sync::{Arc, RwLock};
use std::thread;

/// Writes `writer_value` once (an exclusive `.write()` lock), then spawns
/// `reader_count` threads that each take a shared `.read()` lock and
/// return what they saw.
pub fn readers_see_the_written_value(writer_value: i32, reader_count: usize) -> Vec<i32> {
    let lock = Arc::new(RwLock::new(0));

    {
        let mut writer = lock.write().unwrap();
        *writer = writer_value;
    }

    let handles: Vec<_> = (0..reader_count)
        .map(|_| {
            let lock = Arc::clone(&lock);
            thread::spawn(move || *lock.read().unwrap())
        })
        .collect();

    handles.into_iter().map(|handle| handle.join().unwrap()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_reader_sees_the_value_the_writer_set() {
        assert_eq!(
            readers_see_the_written_value(7, 4),
            vec![7, 7, 7, 7]
        );
    }
}
