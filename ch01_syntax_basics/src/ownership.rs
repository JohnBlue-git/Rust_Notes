//! Ownership, moves, and borrowing — Rust's answer to "copy or reference?"
//!
//! `Copy` types (like `i32`) behave like C++ value types: passing one
//! copies it, the original stays usable. Non-`Copy` types (like `String`,
//! Rust's owned/growable string, roughly `std::string`) are *moved* by
//! default: passing one by value transfers ownership, and the original
//! binding becomes unusable — checked at compile time, not at runtime.

/// Takes ownership of `s` (moves it in), analogous to passing by value in
/// C++ when the callee takes ownership (e.g. `std::string` by value + move).
///
/// Using the original binding after it's been moved is a **compile** error,
/// not a use-after-move bug discovered at runtime (or never discovered):
///
/// ```compile_fail
/// fn take_ownership(s: String) -> usize { s.len() }
///
/// let s = String::from("hello");
/// let len = take_ownership(s);
/// println!("{s}"); // `s` was moved into take_ownership above — no longer valid
/// ```
pub fn take_ownership(s: String) -> usize {
    s.len()
}

/// Borrows `s` immutably (`&String`), analogous to `const std::string&`.
/// The caller keeps ownership and can keep using `s` afterward.
pub fn borrow(s: &String) -> usize {
    s.len()
}

/// Borrows `s` mutably (`&mut String`), analogous to `std::string&`.
pub fn append_exclaim(s: &mut String) {
    s.push('!');
}

/// A value's owner is also what determines *when* it's cleaned up: a
/// `Drop` impl runs automatically when its value goes out of scope, in
/// reverse declaration order — the same deterministic timing as a C++
/// destructor running at the end of a block (RAII), and just as
/// available for more than memory: closing a file, unlocking a mutex,
/// anything that needs to happen "when this value's scope ends." No
/// `delete`/`free` call, and no way to double-free or use-after-free —
/// the compiler won't let the value be used once it's out of scope.
pub struct LoudDrop<'a> {
    name: &'static str,
    log: &'a std::cell::RefCell<Vec<&'static str>>,
}

impl<'a> LoudDrop<'a> {
    pub fn new(name: &'static str, log: &'a std::cell::RefCell<Vec<&'static str>>) -> Self {
        LoudDrop { name, log }
    }
}

impl Drop for LoudDrop<'_> {
    fn drop(&mut self) {
        self.log.borrow_mut().push(self.name);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn move_transfers_ownership() {
        let s = String::from("hello");
        let len = take_ownership(s);
        assert_eq!(len, 5);
        // `s` was moved into `take_ownership` and is no longer valid here.
        // Uncommenting the next line is a compile error, not a runtime one:
        // println!("{s}");
    }

    #[test]
    fn borrow_leaves_original_usable() {
        let s = String::from("hello");
        assert_eq!(borrow(&s), 5);
        // `s` is still valid because `borrow` only took a reference.
        assert_eq!(s, "hello");
    }

    #[test]
    fn mutable_borrow_can_modify_in_place() {
        let mut s = String::from("hi");
        append_exclaim(&mut s);
        assert_eq!(s, "hi!");
    }

    #[test]
    fn values_drop_at_end_of_scope_in_reverse_declaration_order() {
        let log = std::cell::RefCell::new(Vec::new());
        {
            let _first = LoudDrop::new("first", &log);
            let _second = LoudDrop::new("second", &log);
            assert!(log.borrow().is_empty()); // still in scope — nothing dropped yet
        } // both drop here, in reverse declaration order

        assert_eq!(*log.borrow(), vec!["second", "first"]);
    }
}
