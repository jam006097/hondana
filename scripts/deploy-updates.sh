#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
project="${HONDANA_PAGES_PROJECT:-hondana}"
releases="${HONDANA_RELEASES:-$HOME/.hondana-releases/desktop}"
site="${HONDANA_UPDATES_SITE:-$HOME/.hondana-updates-site}"

command -v npx >/dev/null 2>&1 || { echo "npx がありません: Node.js を入れてください"; exit 1; }
[ -z "$(git status --porcelain)" ] || { echo "コミットしていない変更があります"; exit 1; }

rm -rf "$site"
mkdir -p "$site"
cp updates-site/index.html "$site/index.html"
cp updates-site/_headers "$site/_headers"
if [ -f "$releases/latest.json" ]; then
  cp -R "$releases" "$site/desktop"
  echo "デスクトップ版の更新ファイルを置きます: $(cat "$releases/latest.json")"
else
  echo "更新ファイルはまだありません。案内ページだけを置きます"
fi

npx --yes wrangler@4 pages deploy "$site" --project-name "$project" --branch main --commit-hash "$(git rev-parse HEAD)" --commit-dirty=false
