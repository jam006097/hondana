#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
record="docs/live-check.txt"
stores="kindle kobo honto"

shell="mac-shell"

reading="scripts/live-check.sh store-scripts/built/look.js
  crates/adapters/src/desktop.rs crates/adapters/src/desktop/program.rs crates/adapters/src/desktop/reader.rs
  crates/adapters/src/desktop/login.rs crates/adapters/src/desktop/wait.rs
  crates/adapters/src/import.rs crates/adapters/src/reading_place.rs crates/adapters/src/store_code.rs
  crates/domain/src/holding.rs crates/domain/src/values.rs"

opening="crates/desktop/src/windows.rs crates/desktop/src/login.rs crates/desktop/src/store_pages.rs
  crates/desktop/src/shelf_reading.rs crates/desktop/src/book_opening.rs crates/web/src/desktop_bridge.rs
  crates/web/src/app/state.rs crates/web/src/app/cards.rs"

sources_of() {
  local store="${1%-on-mac}"
  if [ "$1" = "$shell" ]; then
    find crates/desktop crates/web crates/adapters/src crates/application/src crates/domain/src -type f \
      -not -path '*/frontend-dist/*' -not -path '*/gen/*' -not -path '*/icons/*' -not -path '*/tests/*' \
      -not -name tauri.conf.json -not -name licenses.html | LC_ALL=C sort
    echo scripts/shell-check.sh scripts/press-help-item.m Cargo.lock
    return
  fi
  echo "$reading store-scripts/built/collect-$store.js"
  [ "$store" = "kindle" ] || echo "store-scripts/built/read-$store.js"
  [ "$store" = "$1" ] || echo "$opening"
}

digest() {
  local sources
  sources=$(sources_of "$1")
  cat $sources > /dev/null || { echo "実物確認の指紋に使うファイルがありません" >&2; return 1; }
  { cat $sources; [ "$1" != "$shell" ] || grep -v '"version":' crates/desktop/tauri.conf.json; } | git hash-object --stdin
}

record_one() {
  local now others
  now=$(digest "$1") || return 1
  touch "$record"
  others=$(grep -v "^$1 " "$record" || true)
  { [ -z "$others" ] || echo "$others"; echo "$1 $(date +%Y-%m-%d) $now"; } | sort > "$record.new"
  mv "$record.new" "$record"
}

if [ "${1:-}" = "--record" ]; then
  record_one "$2"
  [ "$2" = "$shell" ] || record_one "$2-on-mac"
  exit 0
fi

done_for() {
  local now
  now=$(digest "$1") || exit 1
  grep -qE "^$1 [0-9-]+ $now$" "$record" 2>/dev/null
}

stale=""
for store in $stores; do
  done_for "$store" || stale="$stale $store"
done
[ -z "$stale" ] || { echo "実物確認がまだ:$stale（ストアの読み方か開き方を変えたあと、本物のストアで本を開いていません。Mac で bash scripts/live-check.sh$stale）"; exit 1; }
if [ "${1:-}" = "--release" ]; then
  for store in $stores; do
    done_for "$store-on-mac" || stale="$stale $store"
  done
  [ -z "$stale" ] || { echo "版を出す前の実物確認がまだ:$stale（読み込みか本を開く窓の処理を変えました。Mac で bash scripts/live-check.sh$stale）"; exit 1; }
  done_for "$shell" || { echo "Mac の確認がまだ（窓・メニュー・Dock。ログインは要りません。Mac で bash scripts/shell-check.sh）"; exit 1; }
fi
echo "実物確認: 済み"
