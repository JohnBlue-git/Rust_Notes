//! Design 1: thread-per-connection — the simplest TCP server shape, and
//! this chapter's blocking `std::net` baseline. A blocking `accept()`
//! loop hands each connection to its own `std::thread`, which then
//! blocks on that one connection's reads/writes. Direct analog of a
//! blocking C++ `accept()` loop spawning a `std::thread` per client, with
//! no event loop at all.
//!
//! Simplest to reason about, but doesn't scale past a modest connection
//! count — one OS thread per open connection is real, non-negligible
//! overhead. Compare against [`crate::manual_event_loop`] and
//! [`crate::tokio_event_loop`], which handle arbitrarily many connections
//! without one thread each.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener};
use std::thread;

/// Binds to an OS-assigned port, spawns a background thread that runs
/// the accept loop, and returns the address clients can connect to.
///
/// `read_to_end` blocks until EOF — a client that never half-closes its
/// write side would hang this handler thread forever (no timeout, no
/// size cap). Fine for this example's well-behaved test client; a real
/// server would need one or both to defend against a misbehaving peer.
pub fn spawn_echo_server() -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").expect("failed to bind");
    let addr = listener.local_addr().expect("failed to read local addr");

    thread::spawn(move || {
        for incoming in listener.incoming() {
            let Ok(mut stream) = incoming else { continue };
            thread::spawn(move || {
                let mut buf = Vec::new();
                if stream.read_to_end(&mut buf).is_ok() {
                    let _ = stream.write_all(&buf);
                }
            });
        }
    });

    addr
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn echoes_bytes_sent_by_a_client() {
        let addr = spawn_echo_server();
        crate::test_support::assert_echoes_bytes(addr, b"hello over a thread-per-connection server");
    }
}
