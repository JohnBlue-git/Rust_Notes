# Playground

Scratch space for writing and running Rust code while working through the tutorial. Not a tutorial chapter, not a workspace member — `verify.sh` never touches this crate, so nothing you experiment with here can break it.

## Run it

```
./docker/run.sh
```

Edit `src/main.rs`, then re-run the same command. Runs via `cargo run`, so it can use whatever dependencies you add to this crate's `Cargo.toml` — it's independent of the rest of the repo, so it won't affect the tutorial crates' dependency versions.

See [`docker/README.md`](../docker/README.md) for `run.sh`'s other modes (running or testing any other `.rs` file in the repo, not just this crate).
