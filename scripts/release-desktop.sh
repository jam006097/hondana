#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$HOME/.hondana-target}"
key="${HONDANA_UPDATER_KEY:-$HOME/.tauri/hondana-updater.key}"
releases="${HONDANA_RELEASES:-$HOME/.hondana-releases/desktop}"

[ "$(uname -s)" = "Darwin" ] || { echo "Mac で実行してください"; exit 1; }
[ -f "$key" ] || { echo "署名の鍵がありません。先に scripts/updater-keygen.sh"; exit 1; }
[ -s crates/desktop/updater.pub ] || { echo "公開鍵が入っていません。先に scripts/updater-keygen.sh を実行してコミット"; exit 1; }
[ -z "$(git status --porcelain)" ] || { echo "コミットしていない変更があります"; exit 1; }
version=$(node -e 'console.log(require("./crates/desktop/tauri.conf.json").version)')

bash scripts/verify.sh
TAURI_SIGNING_PRIVATE_KEY="$(cat "$key")" TAURI_SIGNING_PRIVATE_KEY_PASSWORD="" \
  bash -c 'cd crates/desktop && cargo tauri build --bundles app'

bundle="$CARGO_TARGET_DIR/release/bundle/macos"
archive=$(ls "$bundle"/*.app.tar.gz)
pub_date=$(date -u +%Y-%m-%dT%H:%M:%SZ)
manifest=$(cargo run -q -p hondana-adapters --example write_update_manifest -- "$version" "$(uname -m)" "$archive.sig" "$pub_date")
file_name=$(sed -n 1p <<<"$manifest")
mkdir -p "$releases/$version"
cp "$archive" "$releases/$version/$file_name"
sed -n 2p <<<"$manifest" > "$releases/latest.json"
echo "版 $version を $releases に用意しました。公開は scripts/deploy.sh（Web版と一緒に Cloudflare Pages へ）。"
