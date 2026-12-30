#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$HOME/.hondana-target}"
command -v xvfb-run >/dev/null 2>&1 || { echo "xvfb-run がないので起動確認は飛ばします（Mac では実機で確認）"; exit 0; }
cargo build -p hondana-desktop --quiet
status=0
WEBKIT_DISABLE_COMPOSITING_MODE=1 timeout 15 xvfb-run -a "$CARGO_TARGET_DIR/debug/hondana-desktop" > /dev/null 2>&1 || status=$?
if [ "$status" -ne 124 ]; then
  echo "デスクトップ版が15秒もたずに終了しました（終了コード $status）"
  exit 1
fi
echo "デスクトップ版は起動して15秒動き続けました"
