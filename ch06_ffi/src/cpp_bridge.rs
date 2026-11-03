//! Calling a real C++ class through `cxx`. The `#[cxx::bridge]` module
//! below is the single source of truth for the boundary: from it, `cxx`
//! generates the Rust side (safe functions) *and* the C++ side (`extern
//! "C"` shims that call the real methods), and `build.rs` compiles the
//! generated C++ against `cpp/account.h` — so a declaration here that
//! doesn't match the real C++ signature is a build error, not undefined
//! behavior at run time.
//!
//! `unsafe extern "C++"` is where the one `unsafe` promise lives: that
//! these functions are sound to call with any arguments their Rust types
//! allow. Having made it once here, call sites need no `unsafe` at all.

#[cxx::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!("ch06_ffi/cpp/account.h");

        type Account;

        fn new_account(balance: i64) -> UniquePtr<Account>;

        fn balance(self: &Account) -> i64;

        // `Result` here tells cxx to wrap the call in try/catch and turn
        // a thrown std::exception into `Err(cxx::Exception)`. Without it,
        // the generated shim is still `noexcept`, so a throw calls
        // std::terminate and aborts the whole process.
        fn withdraw(self: Pin<&mut Account>, amount: i64) -> Result<()>;
    }
}

#[cfg(test)]
mod tests {
    use super::ffi::new_account;

    #[test]
    fn a_successful_withdrawal_updates_the_balance() {
        let mut account = new_account(100);
        account
            .pin_mut()
            .withdraw(30)
            .expect("a withdrawal within the balance should succeed");
        assert_eq!(account.balance(), 70);
    }

    #[test]
    fn a_thrown_cpp_exception_surfaces_as_err() {
        let mut account = new_account(100);
        let err = account
            .pin_mut()
            .withdraw(500)
            .expect_err("overdrawing should throw");
        assert_eq!(err.what(), "insufficient funds: balance 100, requested 500");
        assert_eq!(account.balance(), 100);
    }

    #[test]
    fn a_negative_withdrawal_is_rejected() {
        let mut account = new_account(0);
        let err = account
            .pin_mut()
            .withdraw(i64::MIN)
            .expect_err("a negative amount should throw");
        assert_eq!(err.what(), "negative amount: -9223372036854775808");
        assert_eq!(account.balance(), 0);
    }
}
