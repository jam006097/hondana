#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
[ "$(uname -s)" = "Darwin" ] || { echo "実物確認は Ki の Mac で動かします（ストアのログインはアプリの中にだけあるため）"; exit 1; }
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$HOME/.hondana-target}"
app="$CARGO_TARGET_DIR/debug/hondana-desktop"
! pgrep -f "^$app" >/dev/null || { echo "開いている開発版のアプリを閉じてから実行してください（配布版は開いたままでよい）"; exit 1; }
stores="${*:-kindle kobo honto}"
bash scripts/build-desktop-frontend.sh >/dev/null 2>&1
cargo build -q -p hondana-desktop
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
check() { { "$app" || true; } | { grep '^live-check' || true; } > "$work/$1"; }
export HONDANA_LIVE_CHECK="$stores"
check signed-in
HONDANA_LIVE_CHECK_SIGNED_OUT=1 check signed-out
sed 's/^live-check/ログインあり:/' "$work/signed-in"
sed 's/^live-check/ログインなし:/' "$work/signed-out"
failed=0
for run in signed-in signed-out; do
  grep -qx "live-check update ok" "$work/$run" || { echo "最新バージョンの確認に失敗しました。どのストアも記録しません"; exit 1; }
done
for store in $stores; do
  if grep -qx "live-check $store ok" "$work/signed-in" && grep -qx "live-check $store ok" "$work/signed-out"; then
    bash scripts/live-check-status.sh --record "$store"
  else
    failed=1
  fi
done
[ "$failed" -eq 0 ] || { echo "実物確認に失敗した所があります。直すまで完了と言わない"; exit 1; }
