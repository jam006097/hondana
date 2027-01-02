#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
[ "$(uname -s)" != "Darwin" ] || exec bash scripts/docker.sh bash scripts/verify.sh
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$HOME/.hondana-target}"
exec 9> "$HOME/.hondana-tests.lock"
flock 9
for tool in cargo-about cargo-audit cargo-deny cargo-llvm-cov; do
  command -v "$tool" >/dev/null || { echo "$tool がありません。docs/docker.md の環境で動かしてください"; exit 1; }
done
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
began=$SECONDS

group() {
  local name="$1" from=$SECONDS step
  shift
  for step in "$@"; do
    echo "== $name: $step"
    bash -euo pipefail -c "$step" 2>&1 || { echo "失敗 $name: $step"; return 1; }
  done
  echo "ok   $name（$((SECONDS - from))秒）"
}

at_once() {
  local name status=0
  for name in "$@"; do "$name" > "$work/$name" 2>&1 & pids[$name]=$!; done
  for name in "$@"; do
    if wait "${pids[$name]}"; then tail -1 "$work/$name"; else cat "$work/$name"; status=1; fi
  done
  return "$status"
}
declare -A pids

rules() {
  group rules "cargo fmt --all --check" "bash scripts/check-constraints.sh" "bash scripts/limits.sh" \
    "bash scripts/shell-lint.sh" "bash scripts/typescript.sh" "bash scripts/release-desktop-selftest.sh" "bash scripts/build-site-selftest.sh"
}
selftest() { group selftest "bash scripts/check-constraints-selftest.sh"; }
rust() {
  group rust "cargo clippy --workspace --all-targets -- -D warnings" \
    "cargo clippy -p hondana-web --target wasm32-unknown-unknown -- -D warnings" \
    "cargo clippy --release -p hondana-desktop --all-targets -- -D warnings" \
    "cargo test --workspace --quiet" "bash scripts/coverage.sh"
}
supplies() { group supplies "bash scripts/licenses.sh --check" "cargo-audit audit --quiet"; }
screens() { group screens "bash scripts/e2e.sh"; }
stores() { group stores "bash scripts/fake-store-check.sh --built"; }

bash scripts/node-tools.sh
bash scripts/build-desktop-frontend.sh > "$work/frontend" 2>&1 || { cat "$work/frontend"; exit 1; }
cargo build -q -p hondana-desktop
failed=0
at_once stores screens rules selftest rust supplies || failed=1
group speed "bash scripts/speed.sh" || failed=1
echo "全部で $((SECONDS - began)) 秒"
[ "$failed" -eq 0 ] || { echo "失敗した検査があります（上の「失敗」の行）"; exit 1; }
if [ -n "${HONDANA_CI:-}" ]; then
  bash scripts/live-check-status.sh || echo "実物のストアでの確認は CI の外（Mac で行い docs/live-check.txt に記録）"
  echo "CI の検査はすべて緑"
  exit 0
fi
bash scripts/live-check-status.sh || { echo "コードの検証は緑。実物確認が済むまで「すべて緑」ではありません"; exit 1; }
echo "すべて緑"
