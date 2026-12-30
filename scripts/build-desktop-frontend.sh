#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$HOME/.hondana-target}"
out="$(pwd)/crates/desktop/frontend-dist"
rm -rf "$out"
(cd crates/web && trunk build --release --dist "$out")
rm -f "$out/.trunk-lock" "$out/_headers"
