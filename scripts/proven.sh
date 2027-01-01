#!/usr/bin/env bash
set -euo pipefail
releases="${HONDANA_RELEASES:-$HOME/.hondana-releases/desktop}"
version=$(node -e 'console.log(JSON.parse(require("fs").readFileSync(process.argv[1])).version)' "$releases/latest.json")
proven="$(dirname "$releases")/proven"
digest() { cat "$releases/latest.json" "$releases/$version"/*.app.tar.gz | git hash-object --stdin; }
now=$(digest)
if [ "${1:-}" = "--record" ]; then
  mkdir -p "$proven"
  echo "$now" > "$proven/$version"
  exit 0
fi
[ -f "$proven/$version" ] && [ "$(cat "$proven/$version")" = "$now" ] && exit 0
echo "版 $version の更新を本物のアプリで確かめていません。先に bash scripts/update-check.sh"
exit 1
