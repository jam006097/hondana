#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
record="docs/live-check.txt"
stores="kindle kobo honto"

shared="scripts/live-check.sh scripts/press-help-item.m bookmarklet/built/look.js crates/adapters/src/desktop/program.rs
  crates/desktop/src/main.rs crates/desktop/src/live_check.rs crates/desktop/src/live_check/screen.rs crates/desktop/src/menu.rs crates/desktop/src/login.rs crates/adapters/src/desktop/login.rs crates/adapters/src/desktop/update.rs crates/web/src/app/updates.rs crates/web/src/app/import_panel.rs crates/web/src/app/banners.rs crates/web/src/app/toolbar.rs crates/web/src/app/shelf_panel.rs crates/adapters/src/presenter/notices.rs crates/adapters/src/presenter/logins.rs crates/desktop/build.rs crates/desktop/capabilities/default.json
  crates/adapters/src/desktop.rs crates/adapters/src/desktop/reader.rs crates/adapters/src/desktop/wait.rs
  crates/adapters/src/import.rs crates/adapters/src/reading_place.rs crates/domain/src/holding.rs
  crates/web/src/desktop_bridge.rs crates/web/src/app/state.rs crates/web/src/app/cards.rs"

digest() {
  local sources="$shared bookmarklet/built/collect-$1.js"
  [ "$1" = "kindle" ] || sources="$sources bookmarklet/built/read-$1.js"
  cat $sources > /dev/null || { echo "実物確認の指紋に使うファイルがありません" >&2; exit 1; }
  cat $sources | git hash-object --stdin
}

if [ "${1:-}" = "--record" ]; then
  store="$2"
  touch "$record"
  others=$(grep -v "^$store " "$record" || true)
  { [ -z "$others" ] || echo "$others"; echo "$store $(date +%Y-%m-%d) $(digest "$store")"; } | sort > "$record.new"
  mv "$record.new" "$record"
  exit 0
fi

stale=""
for store in $stores; do
  grep -qE "^$store [0-9-]+ $(digest "$store")$" "$record" 2>/dev/null || stale="$stale $store"
done
[ -z "$stale" ] && { echo "実物確認: 全ストア済み"; exit 0; }
echo "実物確認がまだ:$stale（読み方か開き方を変えたあと、本物のストアで本を開いていません。Mac で bash scripts/live-check.sh$stale）"
exit 1
