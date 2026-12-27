//! A hand-rolled `Future` — the direct analog of C++20's hand-written
//! `promise_type`/awaiter machinery. The difference: C++'s standard gives
//! you only the `co_await`/`co_return` language hook and leaves the
//! entire shape of "what a coroutine returns" up to you (or a third-party
//! library like cppcoro); Rust ships the `Future` trait itself in `std`,
//! so a hand-rolled future like this one and a runtime-provided one (like
//! `tokio::fs::write`'s, in `file_io.rs`) are both just `Future`s to
//! whatever executor is running them — interchangeable, `.await`-able the
//! same way, proven below by awaiting this one inside an ordinary
//! `#[tokio::test]`.

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

/// Becomes ready only after being polled `polls_before_ready` times.
/// Each time it isn't ready yet, it calls `cx.waker().wake_by_ref()`
/// before returning `Poll::Pending` — the contract every `Future` must
/// follow: an executor doesn't busy-spin polling a pending future on its
/// own, it goes to sleep until *something* wakes it, so a future that
/// returns `Pending` without ever waking anyone would hang its task
/// forever. This wake-up handshake is exactly what C++'s awaiter
/// (`await_suspend`/`await_resume`) does — here it's explicit instead of
/// hidden behind a compiler-generated coroutine frame.
///
/// This particular future takes the simplest possible route to satisfying
/// that contract: it wakes itself immediately, every time — a deliberate
/// busy-poll simplification, not a model of how a real I/O or timer
/// future behaves. A real one instead stashes the `Waker` somewhere (a
/// timer wheel, an epoll registration, ...) and calls `.wake()` later,
/// from whatever background code detects the actual event — only *then*
/// does the executor's "asleep until woken" behavior actually save any
/// work.
pub struct PollNTimes {
    remaining_polls: u32,
    ready_value: u32,
}

impl PollNTimes {
    pub fn new(polls_before_ready: u32, ready_value: u32) -> Self {
        PollNTimes {
            remaining_polls: polls_before_ready,
            ready_value,
        }
    }
}

impl Future for PollNTimes {
    type Output = u32;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = self.get_mut();
        if this.remaining_polls == 0 {
            Poll::Ready(this.ready_value)
        } else {
            this.remaining_polls -= 1;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn manual_future_resolves_after_its_pending_polls() {
        let value = PollNTimes::new(3, 42).await;
        assert_eq!(value, 42);
    }
}
