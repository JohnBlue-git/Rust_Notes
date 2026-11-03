//! Runnable companion code for the ch02 build-and-packaging README.
//! Each module maps to one row group in that README's mapping tables.

pub mod utils;

#[cfg(test)]
mod independent_workspace_test {
    /// `independent_workspace/` demonstrates Cargo workspaces as the
    /// sub-project mechanism (README section on workspaces) — but it's
    /// deliberately its own workspace, kept out of this repo's top-level
    /// one, so it stays a self-contained, copy-pasteable demo rather than
    /// getting folded into the tutorial's own build. Proving it actually
    /// builds and passes still goes through this crate's own tests,
    /// which are exercised by `cargo test --workspace` like everything
    /// else — so shell out to a nested `cargo test` here instead of
    /// leaving it unverified.
    #[test]
    fn independent_workspace_builds_and_passes() {
        let nested_dir =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("independent_workspace");

        let status = std::process::Command::new(env!("CARGO"))
            // `--workspace`: the nested workspace's root Cargo.toml also
            // declares its own [package] (the `app` crate), so plain
            // `cargo test` there would only test `app` and silently skip
            // the `engine` member.
            .args(["test", "--workspace"])
            .current_dir(&nested_dir)
            // Don't inherit CARGO_TARGET_DIR from the outer build — this
            // nested workspace should use its own default target/, not
            // contend for the parent's.
            .env_remove("CARGO_TARGET_DIR")
            .status()
            .expect("failed to invoke cargo for independent_workspace");

        assert!(status.success());
    }
}
