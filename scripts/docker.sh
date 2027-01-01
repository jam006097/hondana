#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
command -v docker >/dev/null 2>&1 || { echo "Docker がありません。docs/docker.md の「初回」を見てください"; exit 1; }
docker info >/dev/null 2>&1 || { echo "Docker が動いていません。先に: colima start"; exit 1; }
image="hondana-dev:$(git hash-object docker/Dockerfile | cut -c1-12)"
docker image inspect "$image" >/dev/null 2>&1 || docker build --tag "$image" docker
terminal=()
if [ -t 0 ] && [ -t 1 ]; then terminal=(--interactive --tty); fi
exec docker run --rm --init ${terminal[@]+"${terminal[@]}"} \
  --volume "$PWD:/work/hondana" --volume hondana-home:/root \
  --env CARGO_TARGET_DIR=/root/.hondana-target --volume hondana-node:/work/hondana/node_modules \
  "$image" "$@"
