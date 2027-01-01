#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
if [ "${1:-}" != "--in-docker" ]; then
  git diff --cached --name-status --no-renames | bash scripts/paired-tests.sh
fi
[ "$(uname -s)" != "Darwin" ] || exec bash scripts/docker.sh bash scripts/pre-commit.sh --in-docker
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$HOME/.hondana-target}"
cargo fmt --all --check
bash scripts/check-constraints.sh
bash scripts/limits.sh
bash scripts/shell-lint.sh
bash scripts/typescript.sh
cargo clippy --workspace --all-targets --quiet -- -D warnings
cargo test --workspace --quiet > /dev/null
