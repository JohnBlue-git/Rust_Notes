//! Console I/O — `println!`/`std::io::stdin` in place of `std::cout`/`std::cin`.
//!
//! `println!("{value}")` replaces `std::cout << value << std::endl;`.
//! Reading input replaces `std::cin >>` with `std::io::Read`/`BufRead`. The
//! functions here take a generic reader/writer instead of hardcoding
//! stdin/stdout, purely so the examples can be exercised in a test —
//! `main()` would call them with the real `std::io::stdin()`/`stdout()`.

use std::io::{self, BufRead, Write};

/// Analogous to `std::cout << "Hello, " << name << "!\n";`.
pub fn greet(writer: &mut impl Write, name: &str) -> io::Result<()> {
    writeln!(writer, "Hello, {name}!")
}

/// Analogous to `std::cin >> line;` followed by trimming the newline.
pub fn read_trimmed_line(reader: &mut impl BufRead) -> io::Result<String> {
    let mut line = String::new();
    reader.read_line(&mut line)?;
    Ok(line.trim_end().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greet_writes_formatted_line() {
        let mut output = Vec::new();
        greet(&mut output, "Ferris").unwrap();
        assert_eq!(String::from_utf8(output).unwrap(), "Hello, Ferris!\n");
    }

    #[test]
    fn read_trimmed_line_strips_newline() {
        let mut input = "42 units\n".as_bytes();
        let line = read_trimmed_line(&mut input).unwrap();
        assert_eq!(line, "42 units");
    }
}
