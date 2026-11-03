#!/usr/bin/env bash
# Usage:
#   ./docker/run.sh                       run the playground crate (cargo run; supports Cargo.toml deps)
#   ./docker/run.sh run  path/to/file.rs   compile & run that single standalone .rs file (std only, no deps)
#   ./docker/run.sh test path/to/file.rs   run the tests in that file's module, inside its owning crate
set -euo pipefail
set -x # echo every command this script runs, with variables expanded

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
IMAGE_NAME="rust-notes-toolchain"

docker build -t "$IMAGE_NAME" "$SCRIPT_DIR"

# Prints $1 as an absolute path, erroring if it doesn't exist or isn't
# reachable through the repo bind mount.
resolve_in_repo() {
  local input="$1"
  [ -e "$input" ] || { echo "error: no such file: $input" >&2; exit 1; }
  local abs
  abs="$(cd "$(dirname "$input")" && pwd)/$(basename "$input")"
  case "$abs" in
    "$REPO_ROOT"/*) ;;
    *)
      echo "error: $input is outside the repo ($REPO_ROOT) — it must be reachable through the bind mount" >&2
      exit 1
      ;;
  esac
  echo "$abs"
}

# Docker's default seccomp profile blocks the io_uring_* syscalls
# outright (see ch05_networking's io_uring_event_loop.rs) — this profile
# is that same default plus only those three syscalls allowed.
SECCOMP_PROFILE="$SCRIPT_DIR/seccomp-allow-io-uring.json"

if [ "$#" -eq 0 ]; then
  docker run --rm -it \
    -v "$REPO_ROOT":/workspace \
    -w /workspace/playground \
    --user "$(id -u):$(id -g)" \
    --security-opt "seccomp=$SECCOMP_PROFILE" \
    "$IMAGE_NAME" \
    cargo run
  exit 0
fi

SUBCOMMAND="$1"
RS_FILE="${2:-}"
[ -n "$RS_FILE" ] || { echo "usage: $0 [run|test] path/to/file.rs" >&2; exit 1; }
ABS_PATH="$(resolve_in_repo "$RS_FILE")"

case "$SUBCOMMAND" in
  run)
    REL_PATH="${ABS_PATH#"$REPO_ROOT"/}"

    docker run --rm -it \
      -v "$REPO_ROOT":/workspace \
      -w /workspace \
      --user "$(id -u):$(id -g)" \
      --security-opt "seccomp=$SECCOMP_PROFILE" \
      "$IMAGE_NAME" \
      bash -c "rustc '$REL_PATH' -o /tmp/run_sh_bin && /tmp/run_sh_bin"
    ;;

  test)
    # Walk up from the file to find the crate it belongs to (nearest Cargo.toml).
    CRATE_DIR="$(dirname "$ABS_PATH")"
    while [ "$CRATE_DIR" != "/" ] && [ ! -f "$CRATE_DIR/Cargo.toml" ]; do
      CRATE_DIR="$(dirname "$CRATE_DIR")"
    done
    [ -f "$CRATE_DIR/Cargo.toml" ] || { echo "error: no Cargo.toml found above $RS_FILE" >&2; exit 1; }

    CRATE_REL="${CRATE_DIR#"$REPO_ROOT"}"
    CRATE_REL="${CRATE_REL#/}"

    SRC_REL="${ABS_PATH#"$CRATE_DIR"/src/}"
    if [ "$SRC_REL" = "$ABS_PATH" ]; then
      # Not under this crate's src/ (e.g. build.rs) — just run the whole crate's tests.
      MODULE_PATH=""
    else
      MODULE_PATH="${SRC_REL%.rs}"
      MODULE_PATH="${MODULE_PATH//\//::}"
      if [ "$MODULE_PATH" = "lib" ] || [ "$MODULE_PATH" = "main" ]; then
        MODULE_PATH=""
      fi
    fi

    CARGO_ARGS=(test)
    if [ -n "$MODULE_PATH" ]; then
      CARGO_ARGS+=("$MODULE_PATH")
    fi

    docker run --rm -it \
      -v "$REPO_ROOT":/workspace \
      -w "/workspace/$CRATE_REL" \
      --user "$(id -u):$(id -g)" \
      --security-opt "seccomp=$SECCOMP_PROFILE" \
      "$IMAGE_NAME" \
      cargo "${CARGO_ARGS[@]}"
    ;;

  *)
    echo "usage: $0 [run|test] path/to/file.rs" >&2
    exit 1
    ;;
esac
