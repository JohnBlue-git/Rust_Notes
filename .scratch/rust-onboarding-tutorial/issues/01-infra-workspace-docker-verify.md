# 01 — Workspace, Docker toolchain, and verify script scaffold

**What to build:** A Cargo workspace skeleton, a Docker image carrying the build toolchain, and a single script that proves the pipeline works end to end — the foundation every topic crate builds on.

**Blocked by:** None — can start immediately

**Status:** ready-for-agent

- [x] Repository is git-initialized with a `.gitignore` appropriate for a Rust workspace (`target/`, etc.)
- [x] Root `Cargo.toml` declares a workspace, ready for topic crates to be added by later tickets (see note below on membership)
- [x] `Dockerfile` builds an image containing the Rust toolchain plus a C/C++ compiler (needed generally for linking and later for the FFI tickets); no tutorial source is copied into the image
- [x] `verify.sh` (or equivalent) bind-mounts the repository into a container from that image and runs `cargo build --workspace && cargo test --workspace`
- [x] Running `verify.sh` exits 0

**Note from implementation:** Cargo refuses to build/test a workspace with zero members (`error: manifest path ... contains no package: the workspace has no members`), so "empty workspace" as originally written isn't achievable. The workspace instead carries one minimal `ch00_pipeline_smoke_test` crate whose sole job is proving the Docker → bind-mount → `cargo build`/`cargo test` pipeline works; it's not tutorial content. `verify.sh` also runs the container as the host UID/GID (`--user "$(id -u):$(id -g)"`) so build artifacts under `target/` land host-owned rather than root-owned.

## Comments

Implemented and verified: `./verify.sh` builds the toolchain image and runs `cargo build --workspace && cargo test --workspace` against the bind-mounted repo, exiting 0 with the smoke test passing. Ready for review.
