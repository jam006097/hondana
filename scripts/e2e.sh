#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$HOME/.hondana-target}"
work="$HOME/.hondana-e2e"
mkdir -p "$work/bundle"
cp e2e/package.json "$work/package.json"
[ -d "$work/node_modules/jsdom" ] || npm install --prefix "$work" --no-audit --no-fund --silent
cargo build -p hondana-web --release --target wasm32-unknown-unknown --quiet
version=$(grep -A1 'name = "wasm-bindgen"' Cargo.lock | grep version | head -1 | cut -d'"' -f2)
find_bindgen() {
  for cache in "$HOME/.cache/trunk" "$HOME/Library/Caches/dev.trunkrs.trunk" "$HOME/Library/Caches/trunk" "${XDG_CACHE_HOME:-$HOME/.cache}/trunk"; do
    if [ -x "$cache/wasm-bindgen-$version/wasm-bindgen" ]; then echo "$cache/wasm-bindgen-$version/wasm-bindgen"; return; fi
  done
}
bindgen=$(find_bindgen)
if [ -z "$bindgen" ]; then
  bash scripts/build-desktop-frontend.sh >/dev/null
  bindgen=$(find_bindgen)
fi
[ -n "$bindgen" ] || { echo "wasm-bindgen $version を用意できませんでした"; exit 1; }
"$bindgen" --target no-modules --no-typescript --out-dir "$work/bundle" "$CARGO_TARGET_DIR/wasm32-unknown-unknown/release/hondana-web.wasm"
cargo run -q -p hondana-adapters --example write_collectors -- "$work/collectors"
HONDANA_COLLECTORS="$work/collectors" HONDANA_BUNDLE="$work/bundle" NODE_PATH="$work/node_modules" node --test e2e/*.test.cjs
