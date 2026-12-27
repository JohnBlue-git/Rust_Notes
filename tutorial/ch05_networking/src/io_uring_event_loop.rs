//! Design 4: a raw `io_uring` event loop — Linux's **completion-based**
//! alternative to the readiness-based model [`crate::manual_event_loop`]
//! and [`crate::tokio_event_loop`] both use. Built directly on the
//! [`io-uring`](https://docs.rs/io-uring) crate: the same low-level
//! building block `tokio-uring`/`monoio`/`glommio` are built on, one
//! layer below any of them — there's no higher-level runtime here at
//! all, just submission/completion queues and raw file descriptors.
//!
//! The shape is inverted from every other design in this chapter. There,
//! you register interest ("tell me when this fd is *ready*"), then you
//! still have to make the syscall yourself. Here, you submit the actual
//! operation up front ("read into this exact buffer"), and the kernel
//! does the read and tells you once it's *done* — no separate
//! readiness-then-syscall step, and critically, the buffer you hand the
//! kernel must not move or be dropped until that completion arrives. That
//! constraint (not readiness-vs-completion itself) is what makes `unsafe`
//! unavoidable here in a way it wasn't in `manual_event_loop.rs`.
//!
//! One ring, one thread, handles arbitrarily many connections — the same
//! "one reactor" shape [`crate::manual_event_loop`] started with, before
//! that module was extended to one reactor per CPU core. A real
//! multi-core `io_uring` server follows the same pattern: one ring per
//! thread, each accepting from its own handle to the shared listening
//! socket — not implemented again here, to keep this module's added
//! complexity scoped to the completion-based model itself.
//!
//! Requires this repo's custom seccomp profile
//! ([`docker/seccomp-allow-io-uring.json`](../../../docker/seccomp-allow-io-uring.json)) —
//! Docker's own default profile blocks the `io_uring_*` syscalls
//! outright, and even with that fixed here, `io_uring` can still be
//! unavailable on another host entirely (disabled by kernel policy, a
//! hardened sandbox, or some CI/cloud environments) — unlike every other
//! design in this chapter, this one is not guaranteed portable.

use io_uring::{opcode, types, IoUring};
use std::collections::HashMap;
use std::net::SocketAddr;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd, RawFd};
use std::thread;

/// A dedicated `user_data` value for the listener's `Accept` completion,
/// distinct from every connection's own id (which starts at 0).
const ACCEPT_USER_DATA: u64 = u64::MAX;

const READ_BUF_LEN: usize = 4096;

enum ConnState {
    /// Accumulating bytes; `buf` is where the *next* read lands — it must
    /// stay put at this exact address until that read's completion
    /// arrives, which is exactly what owning it in a `Box` guarantees:
    /// moving the `Box` (into this struct, into the map) only moves the
    /// pointer, never the heap allocation it points to.
    Reading {
        buf: Box<[u8; READ_BUF_LEN]>,
        received: Vec<u8>,
    },
    /// EOF seen; echoing `buf` back, `offset` bytes already confirmed
    /// written by a prior completion. A write can complete partially
    /// here exactly like a raw non-blocking `write()` can.
    Writing { buf: Box<[u8]>, offset: usize },
}

struct Connection {
    fd: OwnedFd,
    state: ConnState,
}

/// Binds to an OS-assigned port, spawns a background thread running the
/// `io_uring` submission/completion loop, and returns the address
/// clients can connect to.
pub fn spawn_echo_server() -> SocketAddr {
    let std_listener = std::net::TcpListener::bind("127.0.0.1:0").expect("failed to bind");
    let addr = std_listener.local_addr().expect("failed to read local addr");
    let listener_fd: OwnedFd = std_listener.into();

    thread::spawn(move || run_ring(listener_fd));

    addr
}

fn run_ring(listener_fd: OwnedFd) {
    let mut ring = IoUring::new(256).expect(
        "failed to create an io_uring instance \
         (is this container's seccomp profile missing the io_uring_* syscalls?)",
    );
    let mut connections: HashMap<u64, Connection> = HashMap::new();
    let mut next_id: u64 = 0;
    // Whether an Accept still needs to be (re-)submitted. Checked once at
    // the top of every iteration, rather than resubmitted the instant one
    // completes, so a submission-queue-full failure just means "try again
    // next iteration" instead of taking the whole server down — the same
    // resilience `submit_read`/`submit_write` already have.
    let mut accept_needs_arming = true;

    loop {
        if accept_needs_arming {
            accept_needs_arming = !submit_accept(&mut ring, listener_fd.as_raw_fd());
        }

        ring.submit_and_wait(1).expect("io_uring_enter failed");

        // Collect this batch of completions into an owned Vec first: the
        // completion queue borrows `ring`, and handling a completion
        // often needs to submit a new operation on the same `ring` —
        // two live borrows of it at once, which `ring.submission()` and
        // `ring.completion()` (each taking `&mut self`) won't allow
        // simultaneously.
        let completions: Vec<(u64, i32)> = ring
            .completion()
            .map(|cqe| (cqe.user_data(), cqe.result()))
            .collect();

        for (user_data, result) in completions {
            if user_data == ACCEPT_USER_DATA {
                accept_needs_arming = true;
                handle_accept_completion(&mut ring, result, &mut connections, &mut next_id);
            } else {
                handle_connection_completion(&mut ring, user_data, result, &mut connections);
            }
        }
    }
}

/// Submits an `Accept` on `listener_fd`; returns `false` (instead of
/// panicking) if the submission queue is full, so a momentary burst of
/// resubmissions elsewhere can't take the whole server down just because
/// re-arming accept had to wait a cycle — see `accept_needs_arming` above.
fn submit_accept(ring: &mut IoUring, listener_fd: RawFd) -> bool {
    let entry = opcode::Accept::new(types::Fd(listener_fd), std::ptr::null_mut(), std::ptr::null_mut())
        .build()
        .user_data(ACCEPT_USER_DATA);
    unsafe { ring.submission().push(&entry) }.is_ok()
}

/// Submits a `Read` targeting `buf_ptr`; returns `false` (instead of
/// panicking) if the submission queue is full, so a single connection
/// under resource pressure can be dropped without taking the whole ring
/// down.
fn submit_read(ring: &mut IoUring, id: u64, fd: RawFd, buf_ptr: *mut u8, buf_len: u32) -> bool {
    let entry = opcode::Read::new(types::Fd(fd), buf_ptr, buf_len)
        .build()
        .user_data(id);
    unsafe { ring.submission().push(&entry) }.is_ok()
}

/// Submits a `Write` from `buf_ptr`; see [`submit_read`] for why this
/// returns `bool` instead of panicking.
fn submit_write(ring: &mut IoUring, id: u64, fd: RawFd, buf_ptr: *const u8, buf_len: u32) -> bool {
    let entry = opcode::Write::new(types::Fd(fd), buf_ptr, buf_len)
        .build()
        .user_data(id);
    unsafe { ring.submission().push(&entry) }.is_ok()
}

/// The listener's `Accept` completed (or failed). `io_uring` accepts are
/// one-shot, unlike `epoll`'s persistent readability — the caller marks
/// `accept_needs_arming` so a fresh one gets submitted, but not from
/// inside here (see `run_ring`'s single re-arm point).
fn handle_accept_completion(
    ring: &mut IoUring,
    result: i32,
    connections: &mut HashMap<u64, Connection>,
    next_id: &mut u64,
) {
    if result < 0 {
        eprintln!(
            "io_uring_event_loop: accept failed, continuing: {}",
            std::io::Error::from_raw_os_error(-result)
        );
        return;
    }

    let fd = unsafe { OwnedFd::from_raw_fd(result) };
    let id = *next_id;
    *next_id += 1;

    let mut buf = Box::new([0u8; READ_BUF_LEN]);
    if submit_read(ring, id, fd.as_raw_fd(), buf.as_mut_ptr(), buf.len() as u32) {
        connections.insert(
            id,
            Connection {
                fd,
                state: ConnState::Reading {
                    buf,
                    received: Vec::new(),
                },
            },
        );
    }
    // If the read couldn't even be submitted, `fd` (and `buf`) just drop
    // here — the connection is closed before it was ever tracked.
}

/// One connection's in-flight `Read` or `Write` completed. Which one it
/// was is never encoded in `user_data` — it doesn't need to be, since a
/// connection only ever has one operation outstanding at a time, and its
/// current `ConnState` variant already says which.
fn handle_connection_completion(
    ring: &mut IoUring,
    id: u64,
    result: i32,
    connections: &mut HashMap<u64, Connection>,
) {
    let Some(conn) = connections.get_mut(&id) else {
        return;
    };
    let fd = conn.fd.as_raw_fd();

    let done = match &mut conn.state {
        ConnState::Reading { buf, received } => {
            if result < 0 {
                true
            } else if result == 0 {
                // EOF: the client half-closed its write side. Echo back
                // whatever accumulated, if anything.
                let reply = std::mem::take(received).into_boxed_slice();
                if reply.is_empty() {
                    true
                } else {
                    let submitted = submit_write(ring, id, fd, reply.as_ptr(), reply.len() as u32);
                    if submitted {
                        conn.state = ConnState::Writing { buf: reply, offset: 0 };
                    }
                    !submitted
                }
            } else {
                let n = result as usize;
                received.extend_from_slice(&buf[..n]);
                !submit_read(ring, id, fd, buf.as_mut_ptr(), buf.len() as u32)
            }
        }
        ConnState::Writing { buf, offset } => {
            if result <= 0 {
                true
            } else {
                *offset += result as usize;
                if *offset >= buf.len() {
                    true
                } else {
                    let remaining_ptr = unsafe { buf.as_ptr().add(*offset) };
                    let remaining_len = (buf.len() - *offset) as u32;
                    !submit_write(ring, id, fd, remaining_ptr, remaining_len)
                }
            }
        }
    };

    if done {
        // OwnedFd's Drop closes the fd synchronously — fine here, since
        // reaching `done` means no operation targeting this connection
        // is still outstanding.
        connections.remove(&id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn echoes_bytes_sent_by_a_client() {
        let addr = spawn_echo_server();
        crate::test_support::assert_echoes_bytes(addr, b"hello over a raw io_uring event loop");
    }

    #[test]
    fn echoes_a_message_larger_than_one_write_call_can_accept() {
        // Same reasoning as manual_event_loop's equivalent test: large
        // enough that a single Write completion can't possibly cover it,
        // genuinely exercising the ConnState::Writing partial-completion
        // path.
        let addr = spawn_echo_server();
        let message = vec![0xCDu8; 16 * 1024 * 1024];
        crate::test_support::assert_echoes_bytes(addr, &message);
    }
}
