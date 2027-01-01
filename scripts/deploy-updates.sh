#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
project="${HONDANA_PAGES_PROJECT:-hondana}"
releases="${HONDANA_RELEASES:-$HOME/.hondana-releases/desktop}"
site="${HONDANA_UPDATES_SITE:-$HOME/.hondana-updates-site}"

command -v npx >/dev/null 2>&1 || { echo "npx がありません: Node.js を入れてください"; exit 1; }
[ -z "$(git status --porcelain)" ] || { echo "コミットしていない変更があります"; exit 1; }

HONDANA_RELEASES="$releases" bash scripts/proven.sh

rm -rf "$site"
mkdir -p "$site"
HONDANA_RELEASES="$releases" bash scripts/build-site.sh "$site"
cp updates-site/_headers "$site/_headers"
cp -R "$releases" "$site/desktop"
too_big=$(find "$site" -type f -size +25M)
[ -z "$too_big" ] || { echo "Cloudflare Pages に置けない大きさのファイルがあります: $too_big"; exit 1; }
echo "配布ページとデスクトップ版のファイルを置きます: $(cat "$releases/latest.json")"

npx --yes wrangler@4 pages deploy "$site" --project-name "$project" --branch main --commit-hash "$(git rev-parse HEAD)" --commit-dirty=false
