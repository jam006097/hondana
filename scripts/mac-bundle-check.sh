#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
[ "$(uname -s)" = "Darwin" ] || { echo "Mac で作った配布物を確かめます"; exit 1; }
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$HOME/.hondana-target}"
bundle="$CARGO_TARGET_DIR/release/bundle"
stop() { echo "$1"; exit 1; }
app=$(ls -d "$bundle"/macos/*.app 2>/dev/null | head -1)
dmg=$(ls "$bundle"/dmg/*.dmg 2>/dev/null | head -1)
[ -n "$app" ] || stop "アプリ（.app）ができていません"
[ -n "$dmg" ] || stop "dmg ができていません"
version=$(node -e 'console.log(require("./crates/desktop/tauri.conf.json").version)')
shown=$(/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "$app/Contents/Info.plist")
[ "$shown" = "$version" ] || stop "アプリの版 $shown が tauri.conf.json の $version と違います"
lipo -archs "$app/Contents/MacOS/"* | grep -qw arm64 || stop "Apple silicon 用になっていません"
! grep -rqaF "$HOME" "$app" || stop "アプリの中に、ビルドした Mac のユーザー名を含む場所が残っています"
hdiutil verify "$dmg" > /dev/null || stop "dmg が壊れています"
echo "ok   配布物 $(basename "$app") $version（$(du -sh "$dmg" | cut -f1) の dmg）"
