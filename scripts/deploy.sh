#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
project="${HONDANA_PAGES_PROJECT:-hondana}"
dist="${HONDANA_DIST:-$HOME/.hondana-dist}"

need() { command -v "$1" >/dev/null 2>&1 || { echo "$1 がありません: $2"; exit 1; }; }
need cargo "https://rustup.rs の手順で Rust を入れてください"
need trunk "cargo install --locked trunk で入れてください"
need npx "Node.js を入れてください"
rustup target list --installed | grep -qx wasm32-unknown-unknown || {
  echo "wasm32-unknown-unknown がありません: rustup target add wasm32-unknown-unknown"; exit 1; }

[ -z "$(git status --porcelain)" ] || { echo "コミットしていない変更があります。公開するのはコミット済みの内容だけです"; exit 1; }

HONDANA_DIST="$dist" bash scripts/build.sh
releases="${HONDANA_RELEASES:-$HOME/.hondana-releases/desktop}"
if [ -f "$releases/latest.json" ]; then
  cp -R "$releases" "$dist/desktop"
  echo "デスクトップ版の更新ファイルも一緒に公開します: $(cat "$releases/latest.json")"
fi
bash scripts/verify.sh
grep -q "sha256-" "$dist/_headers" || { echo "CSP にハッシュが入っていません"; exit 1; }

npx --yes wrangler@4 pages deploy "$dist" --project-name "$project" --branch main --commit-hash "$(git rev-parse HEAD)" --commit-dirty=false
