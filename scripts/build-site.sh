#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
out="$1"
releases="${HONDANA_RELEASES:-$HOME/.hondana-releases/desktop}"
stop() { echo "$1" >&2; exit 1; }

[ -f "$releases/latest.json" ] || stop "配布する版がありません（先に scripts/release-desktop.sh）"
version=$(node -e 'console.log(JSON.parse(require("fs").readFileSync(process.argv[1], "utf8")).version)' "$releases/latest.json")
folder="$releases/$version"
dmg=$(cd "$folder" 2>/dev/null && ls -- *.dmg 2>/dev/null | head -1) || true
[ -n "$dmg" ] || stop "版 $version の dmg がありません"
sha=$(awk -v name="$dmg" '{ file = $0; sub(/^[0-9a-f]+ +\*?/, "", file); if (file == name) print $1 }' "$folder/SHA256SUMS")
[ -n "$sha" ] || stop "SHA256SUMS に $dmg がありません"
[ "$(shasum -a 256 "$folder/$dmg" | cut -d' ' -f1)" = "$sha" ] || stop "$dmg の SHA-256 が SHA256SUMS と合いません"

macos="${HONDANA_SITE_MACOS:-$(sw_vers -productVersion 2>/dev/null || true)}"
arch="${HONDANA_SITE_ARCH:-$(uname -m)}"
[ -n "$macos" ] || stop "動作を確かめた macOS の版が分かりません（Mac で実行してください）"
case "$arch" in
  arm64|aarch64) chip="Apple シリコン" ;;
  x86_64) chip="Intel" ;;
  *) stop "知らない CPU です: $arch" ;;
esac

data_dirs="${HONDANA_SITE_DATA_DIRS:-}"
if [ -z "$data_dirs" ]; then
  for dir in "Library/WebKit/dev.hondana.desktop" "Library/Application Support/dev.hondana.desktop" "Library/Caches/dev.hondana.desktop"; do
    [ -d "$HOME/$dir" ] && data_dirs="$data_dirs${data_dirs:+|}~/$dir"
  done
fi
[ -n "$data_dirs" ] || stop "アプリのデータの場所が見つかりません（この Mac でアプリを一度使ってから実行してください）"

mkdir -p "$out"
cp site-draft/index.html site-draft/privacy.html site-draft/site.css site-draft/icon.png "$out/"
node scripts/fill-site.cjs "$out" "$version" "$dmg" "$sha" "$macos" "$chip" "$data_dirs" "${HONDANA_SITE_DATE:-$(TZ=Asia/Tokyo date +%Y-%m-%d)}"
! grep -l "【" "$out"/*.html || stop "埋めていない【】が残っています"
echo "配布ページを作りました: 版 $version、$dmg"
