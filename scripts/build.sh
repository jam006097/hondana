#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$HOME/.hondana-target}"
dist="${HONDANA_DIST:-$HOME/.hondana-dist}"
rm -rf "$dist"
(cd crates/web && trunk build --release --dist "$dist")
rm -f "$dist/.trunk-lock"
node scripts/csp-hash.cjs "$dist"
echo "$dist にできました"
