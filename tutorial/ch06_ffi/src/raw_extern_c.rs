//! The raw mechanism, before any tooling: declare a C function by hand in
//! an `extern "C"` block, then call it. The function here is libc's own
//! `strlen`, which every Rust program on Linux already links against, so
//! no build step is involved.
//!
//! The compiler takes this declaration entirely on trust. It can't see
//! the C side, so it can't check that the signature matches (only a
//! missing symbol gets caught, by the linker) — the `unsafe` on the block
//! is you vouching that it does. Nor can it check that a pointer you pass
//! is valid — which is why every *call* is `unsafe` too.

use std::ffi::{c_char, CStr};

unsafe extern "C" {
    fn strlen(s: *const c_char) -> usize;
}

/// `&CStr` guarantees exactly what `strlen` needs — a pointer to live
/// bytes ending in a NUL — so this wrapper can be safe to call.
pub fn c_string_length(s: &CStr) -> usize {
    // SAFETY: a `CStr` is always NUL-terminated and borrowed for the
    // whole call.
    unsafe { strlen(s.as_ptr()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_bytes_up_to_the_nul_terminator() {
        assert_eq!(c_string_length(c"hello"), 5);
        assert_eq!(c_string_length(c""), 0);
    }
}
