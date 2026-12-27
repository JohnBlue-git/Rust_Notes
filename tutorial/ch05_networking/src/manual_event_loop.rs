//! Design 2: a manual, readiness-based event loop — the direct analog of
//! a C++ engineer hand-picking `select`/`poll`/`epoll` themselves. Built
//! on [`mio`](https://docs.rs/mio), the same portable readiness-
//! notification crate `tokio`'s own reactor uses under the hood (`epoll`
//! on Linux, `kqueue` on BSD/macOS, IOCP on Windows) — this module *is*
//! what that reactor does on your behalf. Compare directly against
//! [`crate::tokio_event_loop`]: same job, same underlying mechanism, but
//! there `async`/`.await` does all of this module's bookkeeping for you —
//! including the partial-write handling below, which `AsyncWriteExt::
//! write_all` does invisibly.
//!
//! Runs one reactor per available CPU core — the same default worker
//! count `#[tokio::main]` uses for `tokio_event_loop.rs` in real
//! deployment — each with its own `Poll` and its own connections,
//! accepting independently from a clone of the same listening socket.
//! Real epoll servers use this shape (or its modern refinement,
//! `SO_REUSEPORT`) to spread connections across cores instead of one
//! thread handling every connection's I/O, at the cost of a well-known
//! wrinkle: when a connection arrives, more than one reactor's
//! `poll.poll()` can wake for it, but only one of them actually wins the
//! race to `accept()` it — every other reactor just sees an ordinary
//! `WouldBlock`. That's the "thundering herd" problem; `SO_REUSEPORT`
//! (or Linux's `EPOLLEXCLUSIVE` flag) exist specifically to avoid waking
//! every waiter for one connection, and aren't used here, to keep this
//! example to what safe `mio` alone exposes. Within one reactor, dispatch
//! is still entirely serial — see [`crate::thread_per_connection`] for
//! genuine one-thread-per-connection instead.

use mio::net::{TcpListener, TcpStream};
use mio::{Events, Interest, Poll, Token};
use std::collections::HashMap;
use std::io::{ErrorKind, Read, Write};
use std::net::SocketAddr;
use std::thread;

const LISTENER_TOKEN: Token = Token(0);

/// A connection is either still accumulating the client's bytes, or has
/// seen EOF and is echoing them back. `mio` (like real epoll) only ever
/// promises a socket *can* accept more bytes right now, not that a given
/// write will fully complete — the OS send buffer can fill mid-write, so
/// `Writing` tracks whatever's left to send after a partial write.
enum ConnectionState {
    Reading(Vec<u8>),
    Writing { remaining: Vec<u8> },
}

struct Connection {
    stream: TcpStream,
    state: ConnectionState,
}

/// Binds to an OS-assigned port, spawns one reactor thread per available
/// CPU core — each accepting independently from its own clone of the
/// same listening socket — and returns the address clients can connect
/// to.
pub fn spawn_echo_server() -> SocketAddr {
    let std_listener = std::net::TcpListener::bind("127.0.0.1:0").expect("failed to bind");
    std_listener
        .set_nonblocking(true)
        .expect("failed to set the listener non-blocking");
    let addr = std_listener.local_addr().expect("failed to read local addr");

    let reactor_count = thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
    for _ in 0..reactor_count {
        // A clone shares the same underlying socket (and, since it was
        // already set non-blocking, the same non-blocking status —
        // that's a property of the open file description, not the fd),
        // so every reactor accepts from the same kernel-level backlog.
        let cloned = std_listener
            .try_clone()
            .expect("failed to clone the listener for a new reactor");
        thread::spawn(move || run_reactor(TcpListener::from_std(cloned)));
    }

    addr
}

/// One reactor: its own `Poll` instance, its own connections, accepting
/// independently from its own handle onto the shared listening socket.
fn run_reactor(mut listener: TcpListener) {
    let mut poll = Poll::new().expect("failed to create an epoll/kqueue instance");
    poll.registry()
        .register(&mut listener, LISTENER_TOKEN, Interest::READABLE)
        .expect("failed to register the listener");

    let mut events = Events::with_capacity(128);
    let mut connections: HashMap<Token, Connection> = HashMap::new();
    let mut next_token = 1usize;

    loop {
        poll.poll(&mut events, None)
            .expect("epoll_wait/kevent failed");

        for event in events.iter() {
            if event.token() == LISTENER_TOKEN {
                accept_pending_connections(&listener, &mut poll, &mut connections, &mut next_token);
            } else {
                service_connection(&mut poll, event.token(), &mut connections);
            }
        }
    }
}

/// The listener being readable means one or more connections are ready
/// to `accept()` on *this* reactor's handle to the shared listening
/// socket — another reactor may have already taken one (the thundering
/// herd the module doc mentions), which just surfaces here as an
/// ordinary `WouldBlock`, not an error. `accept()` itself is non-blocking
/// here, so keep accepting until it would block — a single readiness
/// notification can represent more than one waiting connection.
fn accept_pending_connections(
    listener: &TcpListener,
    poll: &mut Poll,
    connections: &mut HashMap<Token, Connection>,
    next_token: &mut usize,
) {
    loop {
        match listener.accept() {
            Ok((mut stream, _peer_addr)) => {
                let token = Token(*next_token);
                *next_token += 1;
                if poll
                    .registry()
                    .register(&mut stream, token, Interest::READABLE)
                    .is_ok()
                {
                    connections.insert(
                        token,
                        Connection {
                            stream,
                            state: ConnectionState::Reading(Vec::new()),
                        },
                    );
                }
            }
            Err(e) if e.kind() == ErrorKind::WouldBlock => return,
            // A single failed accept (e.g. the peer reset the connection
            // before accept() completed) shouldn't take down every other
            // already-open connection — log and keep the event loop
            // running instead of panicking the whole thread.
            Err(e) => {
                eprintln!("manual_event_loop: accept failed, continuing: {e}");
                return;
            }
        }
    }
}

/// One connection became readable or writable. Dispatches on which phase
/// it's in and closes/deregisters it once fully echoed (or on error).
fn service_connection(poll: &mut Poll, token: Token, connections: &mut HashMap<Token, Connection>) {
    let Some(conn) = connections.get_mut(&token) else {
        return;
    };

    let done = match &mut conn.state {
        ConnectionState::Reading(received) => match read_available(&mut conn.stream, received) {
            ReadOutcome::WouldBlock => false,
            ReadOutcome::Error => true,
            ReadOutcome::Eof => {
                let mut remaining = std::mem::take(received);
                match write_available(&mut conn.stream, &mut remaining) {
                    WriteOutcome::Done => true,
                    WriteOutcome::Error => true,
                    WriteOutcome::Partial => {
                        conn.state = ConnectionState::Writing { remaining };
                        // Nothing more to read after EOF — switch to
                        // waiting for send-buffer space instead.
                        let _ = poll
                            .registry()
                            .reregister(&mut conn.stream, token, Interest::WRITABLE);
                        false
                    }
                }
            }
        },
        ConnectionState::Writing { remaining } => match write_available(&mut conn.stream, remaining) {
            WriteOutcome::Done => true,
            WriteOutcome::Error => true,
            WriteOutcome::Partial => false,
        },
    };

    if done {
        if let Some(mut conn) = connections.remove(&token) {
            let _ = poll.registry().deregister(&mut conn.stream);
        }
    }
}

enum ReadOutcome {
    Eof,
    WouldBlock,
    Error,
}

/// Reads everything currently available into `received`, retrying on a
/// signal interruption, stopping once the socket would block (nothing
/// more to read *yet*, not EOF) or a real EOF/error is hit.
fn read_available(stream: &mut TcpStream, received: &mut Vec<u8>) -> ReadOutcome {
    let mut chunk = [0u8; 1024];
    loop {
        match stream.read(&mut chunk) {
            Ok(0) => return ReadOutcome::Eof,
            Ok(n) => received.extend_from_slice(&chunk[..n]),
            Err(e) if e.kind() == ErrorKind::WouldBlock => return ReadOutcome::WouldBlock,
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            Err(_) => return ReadOutcome::Error,
        }
    }
}

enum WriteOutcome {
    Done,
    Partial,
    Error,
}

/// Writes as much of `remaining` as the socket will currently accept,
/// draining what's written from the front. A single `write()` call isn't
/// guaranteed to accept everything — the OS send buffer can be smaller
/// than `remaining`, in which case this returns `Partial` and the rest
/// waits for the next writable-readiness event.
fn write_available(stream: &mut TcpStream, remaining: &mut Vec<u8>) -> WriteOutcome {
    while !remaining.is_empty() {
        match stream.write(remaining) {
            Ok(0) => return WriteOutcome::Error, // peer closed its read side
            Ok(n) => {
                remaining.drain(..n);
            }
            Err(e) if e.kind() == ErrorKind::WouldBlock => return WriteOutcome::Partial,
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            Err(_) => return WriteOutcome::Error,
        }
    }
    WriteOutcome::Done
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn echoes_bytes_sent_by_a_client() {
        let addr = spawn_echo_server();
        crate::test_support::assert_echoes_bytes(addr, b"hello over a manual epoll event loop");
    }

    #[test]
    fn echoes_a_message_larger_than_one_write_call_can_accept() {
        // Large enough that a single write() call cannot possibly send
        // it all in one go on any real OS send-buffer size — this
        // genuinely exercises the ConnectionState::Writing /
        // Interest::WRITABLE partial-write path, not just the common
        // small-message case the test above covers.
        let addr = spawn_echo_server();
        let message = vec![0xABu8; 16 * 1024 * 1024];
        crate::test_support::assert_echoes_bytes(addr, &message);
    }
}
