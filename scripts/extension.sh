#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
out="${HONDANA_EXTENSION:-dist/extension}"
rm -rf "$out"
mkdir -p "$out"
cp extension/manifest.json extension/app-page.css extension/background.js extension/app-page.js extension/store-page.js "$out/"
cp bookmarklet/common.js bookmarklet/kindle.js bookmarklet/kobo.js "$out/"
echo "$out にできました"
