//! `pub` / `pub(crate)` / private, mapped against CMake's
//! PUBLIC/PRIVATE/INTERFACE link visibility. The analogy is approximate
//! — CMake's keywords control whether a *dependency* propagates to a
//! target's consumers; Rust's visibility controls whether a *symbol* is
//! reachable from outside its module/crate. Both answer the same
//! question a build author cares about: "what does the outside world get
//! to see and depend on?"
//!
//! Ordinary `#[test]`s inside this crate can't actually prove the
//! difference between these three levels — a test module can reach
//! private and `pub(crate)` items just fine, the same as any other code
//! in the same crate. Only a doctest can: rustdoc compiles each one as
//! genuinely external code, depending on this crate the way another
//! crate would. The three doctests below are what actually prove each
//! visibility boundary, not just assert it in prose.

pub struct Widget {
    /// `pub`: reachable from anywhere, including external dependents —
    /// the closest analog to a CMake PUBLIC/INTERFACE-visible member.
    ///
    /// ```
    /// let widget = ch02_build_and_packaging::utils::visibility::Widget::new("example");
    /// assert_eq!(widget.label, "example");
    /// ```
    pub label: String,

    /// `pub(crate)`: reachable anywhere inside this crate, but not from
    /// an external dependent — closer to a CMake PRIVATE dependency,
    /// visible to this project's own other targets but not exported.
    ///
    /// ```compile_fail
    /// let widget = ch02_build_and_packaging::utils::visibility::Widget::new("example");
    /// let _ = widget.id; // pub(crate) — not visible to external code
    /// ```
    #[allow(dead_code)] // read by this module's own tests only, below
    pub(crate) id: u32,
}

impl Widget {
    pub fn new(label: &str) -> Self {
        Widget {
            label: label.to_string(),
            id: next_id(),
        }
    }
}

/// Private (no visibility keyword at all): reachable only within this
/// module and its children — an implementation detail nothing outside
/// this file can even name, the same as a symbol CMake never installs
/// or exports at all.
///
/// ```compile_fail
/// ch02_build_and_packaging::utils::visibility::next_id(); // private — not reachable at all
/// ```
fn next_id() -> u32 {
    use std::sync::atomic::{AtomicU32, Ordering};
    static NEXT: AtomicU32 = AtomicU32::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn widget_construction_assigns_increasing_ids() {
        let a = Widget::new("a");
        let b = Widget::new("b");
        assert!(b.id > a.id);
    }
}
