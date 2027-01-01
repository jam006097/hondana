#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
[ "$(uname -s)" != "Darwin" ] || exec bash scripts/docker.sh bash scripts/verify.sh
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$HOME/.hondana-target}"
echo "== fmt"; cargo fmt --all --check
echo "== constraints"; bash scripts/check-constraints.sh
echo "== limits"; bash scripts/limits.sh
echo "== shell"; bash scripts/shell-lint.sh
echo "== typescript"; bash scripts/typescript.sh
echo "== constraints selftest"; bash scripts/check-constraints-selftest.sh | { grep -v "^ok" || true; }
echo "== release selftest"; bash scripts/release-desktop-selftest.sh | { grep -v "^ok" || true; }
echo "== site selftest"; bash scripts/build-site-selftest.sh | { grep -v "^ok" || true; }
[ -d crates/desktop/frontend-dist ] || bash scripts/build-desktop-frontend.sh
echo "== clippy"; cargo clippy --workspace --all-targets -- -D warnings
echo "== test"; cargo test --workspace --quiet
if [ -d crates/web ] && grep -q crates/web Cargo.toml; then
  echo "== wasm"; cargo clippy -p hondana-web --target wasm32-unknown-unknown -- -D warnings
fi
echo "== coverage"; bash scripts/coverage.sh
echo "== e2e"; bash scripts/e2e.sh
echo "== speed"; bash scripts/speed.sh
echo "== desktop"; bash scripts/desktop-smoke.sh
if command -v cargo-about >/dev/null 2>&1; then
  echo "== licenses"; bash scripts/licenses.sh --check
else
  echo "== licenses: cargo-about がないので飛ばします（cargo install --locked cargo-about@0.8.4）"
fi
if command -v cargo-audit >/dev/null 2>&1; then
  echo "== audit"; cargo-audit audit --quiet
else
  echo "== audit: cargo-audit がないので飛ばします（cargo install --locked cargo-audit）"
fi
echo "== live check"; 
if bash scripts/live-check-status.sh; then
  echo "すべて緑"
else
  echo "コードの検証は緑。実物確認が済むまで「すべて緑」ではありません"
fi
