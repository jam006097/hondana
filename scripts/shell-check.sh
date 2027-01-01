#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
[ "$(uname -s)" = "Darwin" ] || { echo "Mac のメニュー・Dock・窓の確認は Mac で動かします"; exit 1; }
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$HOME/.hondana-target}"
app="$CARGO_TARGET_DIR/debug/hondana-desktop"
work=$(cd "$(mktemp -d)" && pwd -P)
cp_app="$work/hondana-desktop"
trap 'pkill -f "^$cp_app" 2>/dev/null || true; rm -rf "$work"' EXIT
bash scripts/build-desktop-frontend.sh > "$work/frontend" 2>&1 || { cat "$work/frontend"; exit 1; }
cargo build -q -p hondana-desktop
clang -Wall -Wextra -Werror -dynamiclib -fobjc-arc -framework AppKit scripts/press-help-item.m -o "$work/press.dylib"
cp "$app" "$cp_app"
run() {
  mkdir "$work/home-$1"
  env "${@:2}" HOME="$work/home-$1" CFFIXED_USER_HOME="$work/home-$1" HONDANA_LIVE_CHECK="kindle kobo honto" HONDANA_LIVE_CHECK_SIGNED_OUT=1 \
    HONDANA_PRESS_MENU="最新バージョンを確認…" DYLD_INSERT_LIBRARIES="$work/press.dylib" "$cp_app" 2>/dev/null > "$work/all-$1" &
  local pid=$!
  for _ in $(seq 180); do kill -0 "$pid" 2>/dev/null || break; sleep 1; done
  kill "$pid" 2>/dev/null && echo "時間切れ: $1" || true
  grep '^live-check' "$work/all-$1" > "$work/$1" || true
}
run reached &
run unreached HONDANA_LIVE_CHECK_UNREACHABLE=1 &
wait
failed=0
for start in reached unreached; do
  sed "s/^live-check/$start:/" "$work/$start"
  for wanted in "dock hidden" "update ok" "kindle ok" "kobo ok" "honto ok"; do
    grep -qx "live-check $wanted" "$work/$start" || { echo "失敗 $start: $wanted が出ていません"; failed=1; }
  done
done
[ "$failed" -eq 0 ] || exit 1
bash scripts/live-check-status.sh --record mac-shell
