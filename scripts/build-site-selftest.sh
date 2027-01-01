#!/usr/bin/env bash
set -euo pipefail
tilde="~"
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
failed=0
releases="$work/releases"

make_release() {
  rm -rf "$releases"
  mkdir -p "$releases/9.8.7"
  echo '{"version":"9.8.7"}' > "$releases/latest.json"
  printf 'dmg' > "$releases/9.8.7/架空 本棚_9.8.7.dmg"
  (cd "$releases/9.8.7" && shasum -a 256 -- * > SHA256SUMS)
}

build() {
  rm -rf "$work/site"
  HONDANA_RELEASES="$releases" HONDANA_SITE_MACOS="15.2" HONDANA_SITE_ARCH="arm64" \
    HONDANA_SITE_DATA_DIRS="$tilde/Library/WebKit/dev.hondana.desktop" HONDANA_SITE_DATE="2027-01-02" \
    bash scripts/build-site.sh "$work/site" 2>&1 || true
}

check() {
  local name="$1" expected="$2" where="$3"
  if grep -qF -- "$expected" "$where"; then echo "ok   $name"; else echo "失敗 $name: 「$expected」が無い"; failed=1; fi
}

make_release
build > "$work/log"
sha=$(cut -d' ' -f1 "$releases/9.8.7/SHA256SUMS")
check "ダウンロードのリンク" 'href="desktop/9.8.7/%E6%9E%B6%E7%A9%BA%20%E6%9C%AC%E6%A3%9A_9.8.7.dmg"' "$work/site/index.html"
check "SHA-256" "$sha" "$work/site/index.html"
check "動作環境" "macOS 15.2（Apple シリコン）" "$work/site/index.html"
check "スマホ版のアンケート" 'href="https://docs.google.com/forms/d/e/' "$work/site/index.html"
check "公開日" "2027年1月2日" "$work/site/privacy.html"
check "データの場所" "「~/Library/WebKit/dev.hondana.desktop」" "$work/site/privacy.html"
if grep -q "【" "$work/site/"*.html; then echo "失敗 【】が残っている"; failed=1; else echo "ok   【】が残らない"; fi

printf 'changed' > "$releases/9.8.7/架空 本棚_9.8.7.dmg"
build > "$work/log"
check "dmg が SHA256SUMS と合わない時は止まる" "SHA-256 が SHA256SUMS と合いません" "$work/log"

rm -rf "$releases"
build > "$work/log"
check "版が無い時は止まる" "配布する版がありません" "$work/log"

[ "$failed" = 0 ] && echo "配布ページの組み立ては正しく働いています"
exit "$failed"
