#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
out="$HOME/.hondana-mutants"
rm -rf "$out"
core="hondana-domain,hondana-application,hondana-adapters"
env -u CARGO_TARGET_DIR CARGO_PROFILE_DEV_DEBUG=0 cargo mutants -p hondana-domain -p hondana-application -p hondana-adapters \
  --test-package "$core" -j 5 -o "$out" "$@" > /dev/null || true
missed="$out/mutants.out/missed.txt"
unexpected=$(sed -E 's/:[0-9]+:[0-9]+:/:/' "$missed" | grep -vxF -f docs/equivalent-mutants.txt || true)
caught=$(wc -l < "$out/mutants.out/caught.txt")
echo "検出したミュータント: $caught 件"
[ "$caught" -gt 0 ] || { echo "計測できていません（元のテストが落ちていないか確かめる）"; exit 1; }
if [ -n "$unexpected" ]; then
  echo "テストで検出できなかった変更があります。テストを足すか、等価なら docs/equivalent-mutants.txt に理由と一緒に足してください:"
  echo "$unexpected"
  exit 1
fi
echo "生き残ったミュータントなし（等価ミュータントを除く）"
