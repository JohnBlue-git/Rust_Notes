//! `std::condition_variable`, mapped to `Condvar` — always paired with a
//! `Mutex` the same way: `Condvar::wait` takes the mutex guard and
//! re-acquires it (returning a new guard) when woken, just like
//! `condition_variable::wait(lock, predicate)` re-locks before returning.

use std::sync::{Arc, Condvar, Mutex};
use std::thread;

/// One thread computes a value and stores it behind the mutex, then
/// notifies; this thread blocks on the condvar until it observes that the
/// slot is filled, then reads the value back out — the same wait/notify
/// handshake as `cv.wait(lock, [&]{ return slot.has_value(); })` +
/// `cv.notify_one()`.
pub fn wait_for_computed_value(input: u32) -> u32 {
    let pair = Arc::new((Mutex::new(None::<u32>), Condvar::new()));
    let worker_pair = Arc::clone(&pair);

    let handle = thread::spawn(move || {
        let (mutex, condvar) = &*worker_pair;
        let result = input * 2;
        let mut slot = mutex.lock().unwrap();
        *slot = Some(result);
        condvar.notify_one();
    });

    let (mutex, condvar) = &*pair;
    let mut slot = mutex.lock().unwrap();
    while slot.is_none() {
        slot = condvar.wait(slot).unwrap();
    }
    let value = slot.unwrap();

    handle.join().unwrap();
    value
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waiter_observes_the_value_the_other_thread_computed() {
        assert_eq!(wait_for_computed_value(21), 42);
    }
}
