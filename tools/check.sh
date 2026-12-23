#!/usr/bin/env bash
# One command that checks formatting, lints and tests (stage A18). Run from anywhere.
# Uses sccache automatically when it is installed (stage A17).
set -euo pipefail
cd "$(dirname "$0")/.."
if command -v sccache >/dev/null 2>&1; then export RUSTC_WRAPPER=sccache; fi
echo "== fmt";    cargo fmt --all -- --check
echo "== clippy"; cargo clippy --workspace --all-targets --locked -- -D warnings
echo "== test";   cargo test --workspace --locked
echo "ALL CHECKS PASSED"
