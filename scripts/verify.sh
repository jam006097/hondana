#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$HOME/.hondana-target}"
echo "== fmt"; cargo fmt --all --check
echo "== constraints"; bash scripts/check-constraints.sh
echo "== clippy"; cargo clippy --workspace --all-targets -- -D warnings
echo "== test"; cargo test --workspace --quiet
if [ -d crates/web ] && grep -q crates/web Cargo.toml; then
  echo "== wasm"; cargo clippy -p hondana-web --target wasm32-unknown-unknown -- -D warnings
fi
if ls bookmarklet/*.test.cjs >/dev/null 2>&1; then
  echo "== bookmarklet"; NODE_PATH="$HOME/.hondana-e2e/node_modules" node --test bookmarklet/*.test.cjs
fi
echo "== e2e"; bash scripts/e2e.sh
echo "== extension"; NODE_PATH="$HOME/.hondana-e2e/node_modules" node --test extension/*.test.cjs
echo "すべて緑"
