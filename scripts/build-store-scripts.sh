#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
out="${1:-bookmarklet/built}"
bundle() {
  node_modules/.bin/esbuild "$@" --bundle --format=iife --target=safari16 \
    --charset=utf8 --log-level=warning --legal-comments=none
}
mkdir -p "$out"
for entry in bookmarklet/entry/collect-*.ts bookmarklet/entry/read-*.ts; do
  bundle "$entry" --outfile="$out/$(basename "$entry" .ts).js"
done
bundle bookmarklet/entry/look.ts --global-name=hondanaLook \
  --outfile="$out/look.js"
