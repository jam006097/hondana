#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$HOME/.hondana-target}"
command -v cargo-about >/dev/null 2>&1 || { echo "cargo-about がありません（cargo install --locked cargo-about@0.8.4）"; exit 2; }
out="crates/web/licenses.html"
fresh="$(mktemp)"
trap 'rm -f "$fresh"' EXIT
cargo about generate --workspace --locked -o "$fresh" docs/licenses/about.hbs 2>/dev/null || {
  echo "about.toml で認めていないライセンスの依存があります。商用で使えるか確かめ、ADR-0013 を見直してから about.toml に足してください"
  cargo about generate --workspace --locked -o "$fresh" docs/licenses/about.hbs 2>&1 | tail -20
  exit 1
}
if [ "${1:-}" = "--check" ]; then
  cmp -s "$fresh" "$out" || {
    echo "ライセンスの一覧が依存と合っていません。bash scripts/licenses.sh で作り直してコミットしてください"
    diff "$out" "$fresh" | head -20
    exit 1
  }
else
  cp "$fresh" "$out"
  echo "$out を作り直しました"
fi
