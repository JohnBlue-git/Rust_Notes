//! File I/O — `std::fs`/`std::io::{Read, Write}` in place of `<fstream>`.
//!
//! `std::fs::write`/`std::fs::read_to_string` cover the common
//! whole-file-at-once case that `std::ofstream`/`std::ifstream` are often
//! used for; `std::fs::File` plus the `Read`/`Write` traits cover streaming.

use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::Path;

/// Analogous to opening an `ofstream` and writing the whole contents.
pub fn write_all(path: &Path, contents: &str) -> io::Result<()> {
    fs::write(path, contents)
}

/// Analogous to opening an `ifstream` and reading the whole contents.
pub fn read_all(path: &Path) -> io::Result<String> {
    fs::read_to_string(path)
}

/// Streaming instead of whole-file-at-once: open a `File`, write through
/// the `Write` trait in chunks. There's no manual close — `file` is
/// dropped (and its handle closed) at the end of this function's scope,
/// unlike C++ where forgetting `ofstream::close()` is a real bug class
/// (though RAII closes it too on scope exit).
pub fn write_in_chunks(path: &Path, chunks: &[&str]) -> io::Result<()> {
    let mut file = File::create(path)?;
    for chunk in chunks {
        file.write_all(chunk.as_bytes())?;
    }
    Ok(())
    // `file` drops here — flushed and closed automatically.
}

/// Streaming read through the `Read` trait, again with no manual close.
pub fn read_via_stream(path: &Path) -> io::Result<String> {
    let mut file = File::open(path)?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    Ok(contents)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn write_then_read_round_trips() {
        let path = std::env::temp_dir().join(format!(
            "ch01_syntax_basics_io_file_test_{}.txt",
            std::process::id()
        ));

        write_all(&path, "line one\nline two").unwrap();
        let contents = read_all(&path).unwrap();

        fs::remove_file(&path).unwrap();

        assert_eq!(contents, "line one\nline two");
    }

    #[test]
    fn streaming_write_then_read_round_trips_with_no_manual_close() {
        let path = std::env::temp_dir().join(format!(
            "ch01_syntax_basics_io_file_stream_test_{}.txt",
            std::process::id()
        ));

        write_in_chunks(&path, &["line one\n", "line two"]).unwrap();
        let contents = read_via_stream(&path).unwrap();

        fs::remove_file(&path).unwrap();

        assert_eq!(contents, "line one\nline two");
    }
}
