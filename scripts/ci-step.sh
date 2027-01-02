#!/usr/bin/env bash
set -uo pipefail
name="$1"
shift
log=$(mktemp)
began=$SECONDS
"$@" 2>&1 | tee "$log"
status=${PIPESTATUS[0]}
took=$((SECONDS - began))
if [ "$status" -ne 0 ]; then
  tail -40 "$log" | grep -v '^\s*$' | sed -e 's/%/%25/g' | tr '\n' '\r' | sed -e 's/\r/%0A/g' > "$log.tail"
  echo "::error title=$name（${took}秒で失敗）::$(cat "$log.tail")"
  exit "$status"
fi
echo "::notice title=$name::${took}秒で通りました"
