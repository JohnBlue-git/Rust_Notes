//! `const`, `static`, and `#[inline]` — Rust's answers to C++'s heavily
//! overloaded `static`/`constexpr`/`inline` keywords. Rust splits what
//! C++ crams into one keyword into several separate, narrower tools.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::OnceLock;

/// `const` is a compile-time constant, copied in at every use site — no
/// fixed memory address is guaranteed, same as C++'s `constexpr`/`const`.
pub const MAX_RETRIES: u32 = 3;

/// A module-level `static` has one fixed address for the whole program —
/// the analog of a C++ namespace-scope global. Rust controls visibility
/// with `pub`/privacy rather than with the `static` keyword itself: this
/// one, being private, is the analog of C++'s "static at file scope gives
/// internal linkage."
static GREETING: &str = "hello";

pub fn greeting() -> &'static str {
    GREETING
}

/// A `static` declared *inside* a function persists across calls — the
/// same behavior as a C++ function-local `static`. The difference: the
/// initializer must be a compile-time constant expression (`AtomicU32::new`
/// is a `const fn`), not arbitrary runtime code that runs once on first call.
///
/// `Ordering::Relaxed` is enough here because this counter is the only
/// shared state involved — nothing else needs to be synchronized against
/// it. Reach for `Acquire`/`Release` (or `SeqCst`) once a static is used
/// to guard access to *other* memory.
pub fn call_count() -> u32 {
    static CALLS: AtomicU32 = AtomicU32::new(0);
    CALLS.fetch_add(1, Ordering::Relaxed) + 1
}

/// Module-level companion to `expensive_greeting`, below, tracking how
/// many times its closure has actually run. It has to live here rather
/// than inside `expensive_greeting` itself — a function-local static
/// isn't reachable from outside that function — which is exactly why
/// this is `expensive_greeting`'s own private implementation detail, not
/// a second public knob.
static EXPENSIVE_GREETING_INIT_COUNT: AtomicU32 = AtomicU32::new(0);

/// For a function-local static that genuinely needs runtime-computed,
/// lazy initialization — what C++ uses a hidden guard variable for —
/// Rust reaches for `OnceLock` instead of a plain `static`.
pub fn expensive_greeting() -> &'static str {
    static CACHE: OnceLock<String> = OnceLock::new();
    CACHE.get_or_init(|| {
        EXPENSIVE_GREETING_INIT_COUNT.fetch_add(1, Ordering::Relaxed);
        format!("{GREETING}, world (computed once)")
    })
}

pub struct Counter {
    pub value: u32,
}

impl Counter {
    /// An associated constant — the analog of a C++ `static constexpr`
    /// class member. It lives on the type itself, not on any instance;
    /// Rust structs have no "static field" syntax.
    pub const STARTING_VALUE: u32 = 0;

    /// An associated function with no `self` parameter — the analog of a
    /// C++ `static` member function, called as `Counter::new()` rather
    /// than through an instance.
    pub fn new() -> Self {
        Counter {
            value: Self::STARTING_VALUE,
        }
    }
}

/// The "mutable `static` shared across every instance" case — a module-
/// level `static`, wrapped in an atomic so mutating it doesn't need
/// `unsafe`. Direct analog of a C++ class using a `static` member
/// variable to track something shared by every instance, e.g. counting
/// how many have ever been created.
static WIDGETS_CREATED: AtomicU32 = AtomicU32::new(0);

pub struct Widget;

impl Widget {
    pub fn new() -> Self {
        WIDGETS_CREATED.fetch_add(1, Ordering::Relaxed);
        Widget
    }
}

pub fn widgets_created() -> u32 {
    WIDGETS_CREATED.load(Ordering::Relaxed)
}

/// `#[inline]` is purely an optimizer hint here, unlike C++'s `inline`,
/// which also relaxes the one-definition rule so a header-defined
/// function can legally appear in multiple translation units. Rust
/// doesn't need that second job — crates aren't assembled by textually
/// including headers into multiple translation units the way C++ is.
#[inline]
pub fn add_one(n: i32) -> i32 {
    n + 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn const_is_a_compile_time_value() {
        assert_eq!(MAX_RETRIES, 3);
    }

    #[test]
    fn module_static_holds_one_shared_value() {
        assert_eq!(greeting(), "hello");
    }

    #[test]
    fn function_local_static_persists_across_calls() {
        assert_eq!(call_count(), 1);
        assert_eq!(call_count(), 2);
        assert_eq!(call_count(), 3);
    }

    #[test]
    fn once_lock_computes_lazily_and_only_once() {
        assert_eq!(expensive_greeting(), "hello, world (computed once)");
        assert_eq!(expensive_greeting(), "hello, world (computed once)");
        assert_eq!(expensive_greeting(), "hello, world (computed once)");
        // The return value alone would look the same even if the closure
        // re-ran every call, since it's deterministic — this is what
        // actually proves "only once":
        assert_eq!(
            EXPENSIVE_GREETING_INIT_COUNT.load(Ordering::Relaxed),
            1
        );
    }

    #[test]
    fn associated_const_and_function_mirror_a_static_member() {
        let counter = Counter::new();
        assert_eq!(counter.value, Counter::STARTING_VALUE);
    }

    #[test]
    fn inline_attributed_function_behaves_normally() {
        assert_eq!(add_one(41), 42);
    }

    #[test]
    fn module_level_static_tracks_state_shared_across_instances() {
        // Widget/WIDGETS_CREATED are exercised only by this test, so an
        // absolute count is safe — no other test's concurrent Widget::new()
        // calls could interfere with it.
        let _a = Widget::new();
        let _b = Widget::new();
        let _c = Widget::new();
        assert_eq!(widgets_created(), 3);
    }
}
