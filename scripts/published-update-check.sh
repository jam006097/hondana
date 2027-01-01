#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
[ "$(uname -s)" = "Darwin" ] || { echo "公開済みの版の更新は Mac で確かめます"; exit 1; }
old="${1:?確かめる古い版を書いてください（例: 0.2.1）}"
releases="${HONDANA_RELEASES:-$HOME/.hondana-releases/desktop}"
wanted=$(node -e 'console.log(JSON.parse(require("fs").readFileSync(0)).version)' <<<"$(curl -fsS https://hondana-efk.pages.dev/desktop/latest.json)")
work=$(cd "$(mktemp -d)" && pwd -P)
trap 'pkill -f "^$work/" 2>/dev/null || true; rm -rf "$work"' EXIT
mkdir "$work/app" "$work/home"
tar -xzf "$releases/$old/hondana-darwin-aarch64.app.tar.gz" -C "$work/app"
app=$(ls -d "$work"/app/*.app)
version_of() { defaults read "$app/Contents/Info.plist" CFBundleShortVersionString 2>/dev/null; }
[ "$(version_of)" = "$old" ] && [ "$old" != "$wanted" ] || { echo "$old は、公開中の $wanted より古い版ではありません"; exit 1; }
codesign --force --deep --sign - "$app" 2>/dev/null
clang -Wall -Wextra -Werror -dynamiclib -fobjc-arc -framework AppKit -framework WebKit scripts/press-update.m -o "$work/press.dylib"
HOME="$work/home" CFFIXED_USER_HOME="$work/home" HONDANA_PRESS_UPDATE=1 DYLD_INSERT_LIBRARIES="$work/press.dylib" \
  "$app/Contents/MacOS/hondana-desktop" >/dev/null 2>&1 &
first=$!
restarted() {
  local now
  now=$(pgrep -f "^$app/Contents/MacOS/" || true)
  [ "$(version_of)" = "$wanted" ] && [ -n "$now" ] && [ "$now" != "$first" ]
}
for _ in $(seq 120); do restarted && break; sleep 0.5; done
sleep 2
restarted || { echo "公開済みの $old は $wanted に更新できませんでした"; exit 1; }
echo "ok   公開済みの $old が、公開中の $wanted に入れ替わって再起動する"
