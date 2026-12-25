#!/usr/bin/env bash
# One command that checks formatting, lints and tests (stage A18). Run from anywhere.
# Add --slow to also run the long overfit tests in release mode.
# Uses sccache automatically when it is installed (stage A17).
set -euo pipefail
cd "$(dirname "$0")/.."
if command -v sccache >/dev/null 2>&1; then export RUSTC_WRAPPER=sccache; fi
echo "== fmt";    cargo fmt --all -- --check
echo "== clippy"; cargo clippy --workspace --all-targets --locked -- -D warnings
echo "== test";   cargo test --workspace --locked
if [ "${1:-}" = "--slow" ]; then
  echo "== slow tests (release build, a few minutes)"
  cargo test --release --workspace --locked -- --ignored
fi
echo "ALL CHECKS PASSED"
