#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$HOME/.hondana-target}"
least=90
bash scripts/node-tools.sh
report=$(mktemp)
trap 'rm -f "$report"' EXIT
node --test --experimental-test-coverage \
  --test-coverage-lines="$least" --test-coverage-branches="$least" --test-coverage-functions="$least" \
  --test-coverage-include='bookmarklet/*.ts' --test-coverage-exclude='bookmarklet/*.test.ts' --test-coverage-exclude='bookmarklet/testing.ts' \
  bookmarklet/*.test.ts > "$report" 2>&1 || { cat "$report"; exit 1; }
for source in bookmarklet/*.ts; do
  case "$source" in *.test.ts | bookmarklet/testing.ts) continue ;; esac
  grep -qE "[ /]$(basename "$source") +\|" "$report" || { echo "テストが1つも読み込んでいません: $source"; exit 1; }
done
grep -E 'all files' "$report"
cargo llvm-cov --quiet -p hondana-domain -p hondana-application -p hondana-adapters \
  --fail-under-lines "$least" --fail-under-functions "$least" --fail-under-regions "$least" \
  --summary-only > "$report" 2>&1 || { cat "$report"; exit 1; }
grep -E '^(Filename|TOTAL)' "$report"
