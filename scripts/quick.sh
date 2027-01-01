#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
[ "$(uname -s)" != "Darwin" ] || exec bash scripts/docker.sh bash scripts/quick.sh
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$HOME/.hondana-target}"
exec 9> "$HOME/.hondana-tests.lock"
flock 9
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
bash scripts/node-tools.sh
(cargo test --workspace --quiet && bash scripts/e2e.sh) > "$work/rust-and-screens" 2>&1 &
first=$!
shopt -s globstar
node --test store-scripts/**/*.test.ts > "$work/store-scripts" 2>&1 &
second=$!
status=0
wait "$first" || { status=1; cat "$work/rust-and-screens"; }
wait "$second" || { status=1; cat "$work/store-scripts"; }
[ "$status" -eq 0 ] || exit 1
echo "テストはすべて緑（$SECONDS 秒）。コミットの前は scripts/verify.sh"
