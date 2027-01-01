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
  --test-coverage-include='store-scripts/shared/**/*.ts' --test-coverage-include='store-scripts/stores/**/*.ts' \
  --test-coverage-exclude='store-scripts/**/*.test.ts' --test-coverage-exclude='store-scripts/shared/testing.ts' \
  'store-scripts/**/*.test.ts' > "$report" 2>&1 || { cat "$report"; exit 1; }
wanted=$(find store-scripts/shared store-scripts/stores -name '*.ts' ! -name '*.test.ts' ! -name testing.ts | wc -l)
measured=$(grep -cE '\.ts +\|' "$report" || true)
[ "$measured" -eq "$wanted" ] || { cat "$report"; echo "テストが1つも読み込んでいないプログラムがあります（$wanted 個のうち $measured 個だけ測れました）"; exit 1; }
grep -E 'all files' "$report"
cargo llvm-cov --quiet -p hondana-domain -p hondana-application -p hondana-adapters \
  --fail-under-lines "$least" --fail-under-functions "$least" --fail-under-regions "$least" \
  --summary-only > "$report" 2>&1 || { cat "$report"; exit 1; }
grep -E '^(Filename|TOTAL)' "$report"
