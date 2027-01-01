#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
out="${1:-store-scripts/built}"
bundle() {
  local said
  said=$(node_modules/.bin/esbuild "$@" --bundle --format=iife \
    --target=safari16 --charset=utf8 --log-level=warning \
    --legal-comments=none 2>&1) || { echo "$said"; exit 1; }
  [ -z "$said" ] || { echo "$said"; echo "esbuild の警告はエラーとして扱う"; exit 1; }
}
mkdir -p "$out"
for entry in store-scripts/entry/collect-*.ts store-scripts/entry/read-*.ts; do
  bundle "$entry" --outfile="$out/$(basename "$entry" .ts).js"
done
bundle store-scripts/entry/look.ts --global-name=hondanaLook \
  --outfile="$out/look.js"
