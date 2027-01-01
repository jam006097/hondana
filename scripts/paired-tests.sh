#!/usr/bin/env bash
set -euo pipefail
changed=$(cat)
product=$(cut -f2 <<<"$changed" | grep -E '^(crates/(domain|application|adapters|web|desktop)/src/.*\.rs|crates/desktop/(build\.rs|capabilities/.*)|store-scripts/(shared|stores|entry)/.*\.ts)$' | grep -vE '\.test\.ts$|/live_check(\.rs|/)|/testing\.ts$' || true)
proof=$(grep -v '^D' <<<"$changed" | cut -f2 | grep -E '^crates/[^/]+/tests/.*\.rs$|\.test\.ts$|/live_check(\.rs|/)|^scripts/(live|update)-check\.sh$' || true)
[ -z "$product" ] || [ -n "$proof" ] && exit 0
echo "機能とテストはセットにする。製品コードだけが変わっています。先に落ちるテストを書いてください:"
echo "$product"
exit 1
