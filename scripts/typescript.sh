#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
bash scripts/node-tools.sh
tools=node_modules/.bin
fresh=$(mktemp -d)
trap 'rm -rf "$fresh"' EXIT
bash scripts/build-store-scripts.sh "$fresh"
failed=0
diff -r "$fresh" store-scripts/built > /dev/null || {
  echo "store-scripts/built が元の TypeScript と違います。bash scripts/docker.sh bash scripts/build-store-scripts.sh で作り直してください"
  failed=1
}
"$tools/tsc" --project . || failed=1
"$tools/eslint" --flag unstable_native_nodejs_ts_config --max-warnings 0 . || failed=1
"$tools/prettier" --check --log-level warn '**/*.ts' package.json tsconfig.json .prettierrc.json || failed=1
exit "$failed"
