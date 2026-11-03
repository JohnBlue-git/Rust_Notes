//! Lifetimes — Rust's compile-time check that a reference never outlives
//! what it points to. C++ has no equivalent: a dangling pointer/reference
//! compiles fine and is undefined behavior at runtime, if it's ever
//! noticed at all. Rust rejects the equivalent code at compile time.
//!
//! Lifetime annotations (`'a`) don't change how long anything lives —
//! they *describe*, in a function or struct signature, how several
//! references' lifetimes relate to each other, so the borrow checker can
//! verify none of them is used after what it points to is gone. Most of
//! the time lifetimes are elided (inferred) and you never write `'a` at
//! all; explicit annotations are only needed when that relationship is
//! ambiguous.

/// Returning a reference tied to a value local to this function can't
/// compile — there's no lifetime that could make the return type valid,
/// since the data wouldn't outlive the call. This is the classic
/// "dangling reference" case, caught here at compile time instead of
/// becoming undefined behavior at runtime the way it would in C++:
///
/// ```compile_fail
/// fn dangle() -> &String {
///     let s = String::from("hello");
///     &s // `s` is dropped when this function returns — nothing left to point at
/// }
/// ```
///
/// The fix: return the owned value instead of a reference to it.
pub fn owned_instead_of_dangling_reference() -> String {
    let s = String::from("hello");
    s
}

/// Two input references of the same type make the output reference's
/// lifetime ambiguous to elision — "does it come from `x` or `y`?" — so
/// it must be spelled out explicitly. `'a` here doesn't pick a specific
/// duration; it means "whichever of `x` and `y` has the shorter lifetime,
/// the return value won't be usable past that point either."
pub fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() {
        x
    } else {
        y
    }
}

/// A struct holding a reference needs a lifetime parameter too: it says
/// "an `Excerpt` can't outlive the string slice it borrows from" — the
/// same relationship a C++ class holding a `const std::string&` member
/// has to maintain by convention, except the compiler actually checks it
/// here instead of trusting the programmer to get it right. Trying to
/// keep an `Excerpt` alive past its source string is a compile error:
///
/// ```compile_fail
/// # struct Excerpt<'a> { part: &'a str }
/// let excerpt;
/// {
///     let text = String::from("First sentence. Second sentence.");
///     excerpt = Excerpt { part: &text[..5] };
/// } // `text` is dropped here
/// println!("{}", excerpt.part); // would reference `text` after it's gone
/// ```
pub struct Excerpt<'a> {
    pub part: &'a str,
}

impl<'a> Excerpt<'a> {
    pub fn new(full_text: &'a str) -> Self {
        let first_sentence = full_text.split('.').next().unwrap_or(full_text);
        Excerpt {
            part: first_sentence,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn owned_return_avoids_the_dangling_case() {
        assert_eq!(owned_instead_of_dangling_reference(), "hello");
    }

    #[test]
    fn longest_picks_the_correct_input_reference() {
        let a = String::from("short");
        let b = String::from("much longer string");
        assert_eq!(longest(&a, &b), "much longer string");
    }

    #[test]
    fn excerpt_borrows_the_first_sentence_from_its_source() {
        let text = String::from("First sentence. Second sentence.");
        let excerpt = Excerpt::new(&text);
        assert_eq!(excerpt.part, "First sentence");
    }
}
