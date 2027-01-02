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
  joined=$(tail -40 "$log" | awk 'NF { gsub(/%/, "%25"); gsub(/\r/, ""); printf "%s%%0A", $0 }')
  echo "::error title=${name}（${took}秒で失敗）::${joined:-何も表示せずに終了コード ${status} で止まりました}"
  exit "$status"
fi
echo "::notice title=$name::${took}秒で通りました"
