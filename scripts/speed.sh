#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$HOME/.hondana-target}"
wasm_budget_bytes=800000
cargo run -q --release -p hondana-adapters --example shelf_speed
wasm="$CARGO_TARGET_DIR/wasm32-unknown-unknown/release/hondana-web.wasm"
[ -f "$wasm" ] || cargo build -q -p hondana-web --release --target wasm32-unknown-unknown
size=$(gzip -9 -c "$wasm" | wc -c)
if [ "$size" -gt "$wasm_budget_bytes" ]; then
  echo "遅い 画面のプログラム（WASM、最適化前・圧縮後）: ${size}バイト（上限 ${wasm_budget_bytes}）。大きな依存を足していないか見直してください"
  exit 1
fi
echo "ok 画面のプログラム（WASM、最適化前・圧縮後）: ${size}バイト（上限 ${wasm_budget_bytes}）"
HONDANA_BUNDLE="$HOME/.hondana-e2e/bundle" node --test --test-reporter=spec e2e/speed.test.ts
