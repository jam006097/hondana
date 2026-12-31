#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
[ "$(uname -s)" = "Darwin" ] || { echo "実物確認は Ki の Mac で動かします（ストアのログインはアプリの中にだけあるため）"; exit 1; }
! pgrep -x hondana-desktop >/dev/null || { echo "開いている「電子書籍まとめ本棚」を閉じてから実行してください"; exit 1; }
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$HOME/.hondana-target}"
stores="${*:-kindle kobo honto}"
bash scripts/build-desktop-frontend.sh >/dev/null 2>&1
cargo build -q -p hondana-desktop
results=$(HONDANA_LIVE_CHECK="$stores" "$CARGO_TARGET_DIR/debug/hondana-desktop" | grep '^live-check' || true)
echo "$results"
failed=0
for store in $stores; do
  if grep -qx "live-check $store ok" <<<"$results"; then
    bash scripts/live-check-status.sh --record "$store"
  else
    failed=1
  fi
done
[ "$failed" -eq 0 ] || { echo "実物確認に失敗したストアがあります。直すまで完了と言わない"; exit 1; }
