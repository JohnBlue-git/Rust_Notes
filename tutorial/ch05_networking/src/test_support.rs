//! Shared test helper: every design in this crate solves the same
//! problem (echo a client's bytes back), so every design's test proves
//! it the same way — connect, send a message, half-close, read the
//! response, assert it matches.

use std::io::{Read, Write};
use std::net::{Shutdown, SocketAddr, TcpStream};

pub(crate) fn assert_echoes_bytes(addr: SocketAddr, message: &[u8]) {
    let mut stream = TcpStream::connect(addr).expect("failed to connect to echo server");
    stream.write_all(message).expect("failed to send message");
    // Half-close the write side so the server sees EOF after this
    // message, instead of blocking forever waiting for more input.
    stream
        .shutdown(Shutdown::Write)
        .expect("failed to shut down write half");

    let mut response = Vec::new();
    stream
        .read_to_end(&mut response)
        .expect("failed to read echoed response");

    assert_eq!(response, message);
}
