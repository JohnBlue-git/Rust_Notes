//! Inter-process communication over a Unix domain socket.
//!
//! Unlike channels, which connect tasks inside one process, a Unix domain
//! socket connects separate local processes using the familiar socket API.

use std::io;
use std::io::copy;
use std::os::unix::net::UnixListener;

/// Accepts one local client and echoes bytes until the client half-closes.
pub fn echo_one_connection(listener: UnixListener) -> io::Result<()> {
    let (mut connection, _) = listener.accept()?;
    let mut reader = connection.try_clone()?;
    copy(&mut reader, &mut connection)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::Shutdown;
    use std::os::unix::net::UnixStream;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::thread;

    static NEXT_SOCKET_ID: AtomicU64 = AtomicU64::new(0);

    #[test]
    fn echoes_bytes_over_a_unix_domain_socket() {
        let socket_path = std::env::temp_dir().join(format!(
            "rust-notes-ipc-{}-{}.sock",
            std::process::id(),
            NEXT_SOCKET_ID.fetch_add(1, Ordering::Relaxed)
        ));
        let listener = UnixListener::bind(&socket_path).expect("failed to bind Unix socket");
        let server = thread::spawn(move || echo_one_connection(listener));

        let mut client =
            UnixStream::connect(&socket_path).expect("failed to connect to Unix socket");
        let message = b"hello over local IPC";
        client.write_all(message).expect("failed to send message");
        client
            .shutdown(Shutdown::Write)
            .expect("failed to half-close client");

        let mut response = Vec::new();
        client
            .read_to_end(&mut response)
            .expect("failed to read response");
        drop(client);
        let server_result = server.join().expect("IPC server thread panicked");
        std::fs::remove_file(&socket_path).expect("failed to remove Unix socket");
        server_result.expect("IPC server failed");
        assert_eq!(response, message);
    }
}
