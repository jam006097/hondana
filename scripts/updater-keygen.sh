#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
key="${HONDANA_UPDATER_KEY:-$HOME/.tauri/hondana-updater.key}"
case "$key" in
  "$PWD"/*) echo "鍵はリポジトリの外に置きます: $key"; exit 1 ;;
esac
command -v cargo-tauri >/dev/null 2>&1 || { echo "cargo install --locked tauri-cli で入れてください"; exit 1; }
if [ -f "$key" ]; then
  echo "鍵はもうあります: $key（作り直すと、入っているアプリが更新を受け取れなくなります）"
else
  mkdir -p "$(dirname "$key")"
  chmod 700 "$(dirname "$key")"
  cargo tauri signer generate --ci -w "$key"
fi
chmod 600 "$key"
cp "$key.pub" crates/desktop/updater.pub
echo "公開鍵を crates/desktop/updater.pub に入れました。これはコミットしてよいものです。"
echo "秘密鍵 $key は、このMacの外に出さないでください。失くすと次の版を配れません（控えはパスワード管理アプリなどへ）。"
