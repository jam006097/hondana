#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
[ "$(uname -s)" = "Darwin" ] || { echo "更新の実物確認は Mac で動かします"; exit 1; }
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$HOME/.hondana-target}"
releases="${HONDANA_RELEASES:-$HOME/.hondana-releases/desktop}"
version=$(node -e 'console.log(JSON.parse(require("fs").readFileSync(process.argv[1])).version)' "$releases/latest.json")
archive="$releases/$version/hondana-darwin-aarch64.app.tar.gz"
port="${HONDANA_UPDATE_CHECK_PORT:-8799}"
! nc -z 127.0.0.1 "$port" 2>/dev/null || { echo "$port 番を別のプログラムが使っています。HONDANA_UPDATE_CHECK_PORT で変えてください"; exit 1; }
work=$(cd "$(mktemp -d)" && pwd -P)
server=""
stop_ours() {
  [ -z "$server" ] || { kill "$server" && wait "$server"; } 2>/dev/null || true
  pkill -f "^$work/" 2>/dev/null || true
}
trap 'stop_ours; rm -rf "$work"' EXIT
stop() { echo "更新の実物確認に失敗しました: $1"; [ ! -s "$work/said" ] || cat "$work/said"; exit 1; }

old_version="0.0.1"
config="{\"version\":\"$old_version\",\"identifier\":\"dev.hondana.updatecheck\",\"bundle\":{\"createUpdaterArtifacts\":false},\"plugins\":{\"updater\":{\"pubkey\":\"$(tr -d '\n' < crates/desktop/updater.pub)\",\"endpoints\":[\"http://127.0.0.1:$port/desktop/latest.json\"]}}}"
(cd crates/desktop && cargo tauri build --debug --bundles app --config "$config") > "$work/build" 2>&1 || { tail -20 "$work/build"; exit 1; }
name=$(node -e 'console.log(require("./crates/desktop/tauri.conf.json").productName)')
built="$CARGO_TARGET_DIR/debug/bundle/macos/$name.app"
version_of() { defaults read "$1/Contents/Info.plist" CFBundleShortVersionString; }

mkdir "$work/home" "$work/other"
tar -xzf "$archive" -C "$work/other"
echo changed > "$(ls -d "$work"/other/*.app)/Contents/Resources/changed.txt"
COPYFILE_DISABLE=1 tar -czf "$work/tampered.tar.gz" -C "$work/other" "$(basename "$work"/other/*.app)"

begin() {
  rm -rf "$work/app" && mkdir "$work/app" && cp -R "$built" "$work/app/"
  app=$(ls -d "$work"/app/*.app)
  [ "$(version_of "$app")" = "$old_version" ] || stop "古い版を用意できません"
  node scripts/update-server.ts "$releases" "$port" "$1" "$work/tampered.tar.gz" &
  server=$!
  : > "$work/said"
  HOME="$work/home" CFFIXED_USER_HOME="$work/home" HONDANA_UPDATE_CHECK=1 "$app/Contents/MacOS/hondana-desktop" > "$work/said" 2>/dev/null &
  first=$!
}

finish() {
  stop_ours
  wait 2>/dev/null || true
  server=""
}

refuses() {
  begin "$1"
  wait "$first" || stop "$2: 断った後の画面が正しくありません"
  grep -qx "live-check update-refused ok" "$work/said" || stop "$2"
  [ "$(version_of "$app")" = "$old_version" ] || stop "$2: アプリが入れ替わりました"
  finish
  echo "ok   $2"
}

restarted() {
  local now
  now=$(pgrep -f "^$app/Contents/MacOS/" || true)
  [ "$(version_of "$app" 2>/dev/null)" = "$version" ] && [ -n "$now" ] && [ "$now" != "$first" ]
}

refuses tampered "改ざんされた更新は入れず、もう一度押せる"
refuses stalled "止まったダウンロードはあきらめ、もう一度押せる"
begin honest
for _ in $(seq 120); do restarted && break; sleep 0.5; done
restarted || stop "$version に入れ替わって再起動しませんでした"
sleep 2
restarted || stop "$version が再起動の後に落ちました"
finish
echo "ok   ボタンを押すと $version に入れ替わり、再起動する"

[ -d "$work/home/Library/WebKit/dev.hondana.desktop" ] || stop "確認用のアプリが、ふだんの本棚のデータの場所を使っています"
bash scripts/proven.sh --record
