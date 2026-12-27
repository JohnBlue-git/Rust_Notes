//! Design 3: an async event loop with `tokio` — the `boost::asio`
//! equivalent (`io_context` + coroutines/`co_spawn` there, `tokio::spawn`
//! + `async fn` here). Explicitly a new paradigm, not a mechanical syntax
//! mapping onto [`crate::thread_per_connection`] or
//! [`crate::manual_event_loop`] — see `ch04_concurrency`'s README for
//! `async`/`.await` fundamentals if that part is unfamiliar; this module
//! assumes it.
//!
//! Same job as [`crate::manual_event_loop`] — one thread (by default),
//! arbitrarily many connections, no thread-per-connection cost — but
//! `tokio`'s reactor does that module's `epoll`/`kqueue` bookkeeping for
//! you. It's built on [`mio`](https://docs.rs/mio), the exact crate
//! `manual_event_loop.rs` uses directly: this module is what that one
//! looks like once something else is doing the polling loop.

use std::net::SocketAddr;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

/// Binds to an OS-assigned port, spawns a background task running the
/// accept loop, and returns the address clients can connect to.
///
/// `read_to_end` awaits until EOF — a client that never half-closes its
/// write side would leave this task waiting forever (no timeout, no size
/// cap), the same caveat [`crate::thread_per_connection`] has.
pub async fn spawn_echo_server() -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("failed to bind");
    let addr = listener.local_addr().expect("failed to read local addr");

    tokio::spawn(async move {
        loop {
            let Ok((mut stream, _peer_addr)) = listener.accept().await else {
                continue;
            };
            tokio::spawn(async move {
                let mut buf = Vec::new();
                if stream.read_to_end(&mut buf).await.is_ok() {
                    let _ = stream.write_all(&buf).await;
                }
            });
        }
    });

    addr
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn echoes_bytes_sent_by_a_client() {
        let addr = spawn_echo_server().await;

        // test_support's helper is a blocking std::net client. On a
        // current-thread runtime (the #[tokio::test] default), calling
        // it directly on this task would block the only OS thread this
        // runtime has — including the spawned server task's ability to
        // ever run. spawn_blocking runs it on tokio's separate blocking
        // thread pool instead, leaving this runtime's thread free to
        // keep servicing the server.
        let message: &[u8] = b"hello over a tokio event loop";
        tokio::task::spawn_blocking(move || crate::test_support::assert_echoes_bytes(addr, message))
            .await
            .expect("blocking client task panicked");
    }
}
