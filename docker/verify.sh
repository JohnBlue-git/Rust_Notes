#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
IMAGE_NAME="rust-notes-toolchain"

docker build -t "$IMAGE_NAME" "$SCRIPT_DIR"

# Docker's default seccomp profile blocks the io_uring_* syscalls
# outright (see ch05_networking's io_uring_event_loop.rs) — this profile
# is that same default plus only those three syscalls allowed.
docker run --rm \
  -v "$REPO_ROOT":/workspace \
  -w /workspace \
  --user "$(id -u):$(id -g)" \
  --security-opt "seccomp=$SCRIPT_DIR/seccomp-allow-io-uring.json" \
  "$IMAGE_NAME" \
  bash -c "cargo build --workspace && cargo test --workspace"
