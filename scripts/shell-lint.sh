#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
command -v shellcheck >/dev/null 2>&1 || { echo "shellcheck がありません。bash scripts/docker.sh bash scripts/shell-lint.sh で動かしてください"; exit 1; }
shellcheck --severity=warning scripts/*.sh
