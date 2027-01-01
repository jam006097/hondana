#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
failed=0
unproven=$(find docs/reviews -name '*.md' | grep -vE '/2026-' | xargs grep -nE '(試して|確かめて|検証して|テストして|動かして)い(ない|ません)|(確かめ|試せ)(られ)?(ない|ません)|未確認|未検証' || true)
[ -z "$unproven" ] || { echo "確かめていない所が残っています。自動で確かめるか、その機能を外してください:"; echo "$unproven"; failed=1; }
open_items=$(awk '/^## /{versioned = /（[0-9]+\./} versioned && /^- \[ \]/{print FILENAME ":" FNR ": " $0}' docs/test-list.md)
[ -z "$open_items" ] || { echo "出す版のテストが終わっていません:"; echo "$open_items"; failed=1; }
exit "$failed"
