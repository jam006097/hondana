#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
stamp="node_modules/.hondana-lock"
if ! cmp -s package-lock.json "$stamp"; then
  npm ci --no-audit --no-fund --silent
  cp package-lock.json "$stamp"
fi
