//! An ordinary `async fn` using `tokio::fs`, awaited with plain `.await` —
//! the direct analog of a C++20 coroutine using `co_await` on a file
//! operation. Deliberately not a networking example (that's this crate's
//! other, separate focus) — waiting on a file write/read is enough to
//! show the `async`/`.await` shape on its own, before anything socket- or
//! event-loop-specific.

use std::path::Path;

pub async fn write_then_read_back(path: &Path, contents: &str) -> std::io::Result<String> {
    tokio::fs::write(path, contents).await?;
    tokio::fs::read_to_string(path).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn round_trips_file_contents() {
        // Unique per process: avoids colliding with another concurrent
        // `cargo test` run touching the same shared temp_dir().
        let path = std::env::temp_dir()
            .join(format!("ch05_file_io_round_trip_test_{}.txt", std::process::id()));

        let result = write_then_read_back(&path, "hello from async").await.unwrap();
        assert_eq!(result, "hello from async");

        let _ = tokio::fs::remove_file(&path).await;
    }
}
