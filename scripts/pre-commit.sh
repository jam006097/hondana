#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
[ "$(uname -s)" != "Darwin" ] || exec bash scripts/docker.sh bash scripts/pre-commit.sh
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$HOME/.hondana-target}"
cargo fmt --all --check
bash scripts/check-constraints.sh
bash scripts/limits.sh
bash scripts/typescript.sh
cargo clippy --workspace --all-targets --quiet -- -D warnings
cargo test --workspace --quiet > /dev/null
