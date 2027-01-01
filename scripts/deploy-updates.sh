#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
project="hondana"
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

version=$(node -e 'console.log(JSON.parse(require("fs").readFileSync(process.argv[1])).version)' "$releases/latest.json")
live="https://hondana-efk.pages.dev"
archive="hondana-darwin-aarch64.app.tar.gz"
arrived() {
  curl -fsS --max-time 30 "$live/desktop/latest.json" | cmp -s - "$releases/latest.json" \
    && curl -fsS --max-time 30 "$live/desktop/$version/$archive" | cmp -s - "$releases/$version/$archive" \
    && grep -qF "（$version）" <<<"$(curl -fsS --max-time 30 "$live/")"
}
for _ in $(seq 30); do arrived && break; sleep 5; done
arrived || { echo "公開した $version が、まだ配布ページに出ていません"; exit 1; }
echo "公開した $version が、配布ページ・案内・更新ファイルにそろいました"
before=$(find "$releases" -mindepth 1 -maxdepth 1 -type d -exec basename {} \; | sort -V | grep -B1 -xF "$version" | head -1)
[ "$before" = "$version" ] || bash scripts/published-update-check.sh "$before"
