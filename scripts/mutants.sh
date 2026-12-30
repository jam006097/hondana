#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
out="$HOME/.hondana-mutants"
rm -rf "$out"
env -u CARGO_TARGET_DIR cargo mutants -p hondana-domain -p hondana-application -p hondana-adapters \
  --test-workspace=true -j 3 -o "$out" > /dev/null || true
missed="$out/mutants.out/missed.txt"
unexpected=$(sed -E 's/:[0-9]+:[0-9]+:/:/' "$missed" | grep -vxF -f docs/equivalent-mutants.txt || true)
caught=$(wc -l < "$out/mutants.out/caught.txt")
echo "検出したミュータント: $caught 件"
if [ -n "$unexpected" ]; then
  echo "テストで検出できなかった変更があります。テストを足すか、等価なら docs/equivalent-mutants.txt に理由と一緒に足してください:"
  echo "$unexpected"
  exit 1
fi
echo "生き残ったミュータントなし（等価ミュータントを除く）"
