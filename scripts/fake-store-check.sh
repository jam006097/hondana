#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
[ "$(uname -s)" != "Darwin" ] || exec bash scripts/docker.sh bash scripts/fake-store-check.sh
[ -f /.dockerenv ] || [ -n "${HONDANA_DISPOSABLE:-}" ] || { echo "使い捨ての証明書を信頼させるので、使い捨ての環境（Docker）の中だけで動かします"; exit 1; }
command -v Xvfb >/dev/null || { echo "Xvfb がありません。画面を出さずに本物のアプリを動かせません"; exit 1; }
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$HOME/.hondana-target}"
app="$CARGO_TARGET_DIR/debug/hondana-desktop"
trusted=/usr/local/share/ca-certificates/hondana-fake-stores.crt
longest=180
work=$(mktemp -d)
screen=""
trap 'rm -rf "$work" "$trusted"; update-ca-certificates --fresh >/dev/null 2>&1 || true; [ -z "$screen" ] || kill "$screen" 2>/dev/null || true' EXIT

if [ "${1:-}" != "--built" ]; then
  bash scripts/build-desktop-frontend.sh > "$work/frontend" 2>&1 || { cat "$work/frontend"; exit 1; }
  cargo build -q -p hondana-desktop
fi
cp "$app" "$work/hondana-desktop"
app="$work/hondana-desktop"
openssl req -x509 -newkey rsa:2048 -nodes -days 1 -subj "/CN=hondana-fake-ca" \
  -keyout "$work/ca-key.pem" -out "$work/ca.pem" 2>/dev/null
openssl req -newkey rsa:2048 -nodes -subj "/CN=hondana-fake-stores" -keyout "$work/key.pem" -out "$work/asked.pem" 2>/dev/null
printf 'subjectAltName=%s\nbasicConstraints=CA:FALSE\n' "$(node e2e/fake-stores.ts --hosts)" > "$work/names"
openssl x509 -req -days 1 -in "$work/asked.pem" -CA "$work/ca.pem" -CAkey "$work/ca-key.pem" \
  -extfile "$work/names" -out "$work/cert.pem" 2>/dev/null
cp "$work/ca.pem" "$trusted"
update-ca-certificates >/dev/null 2>&1
Xvfb -displayfd 3 3> "$work/display" > /dev/null 2>&1 &
screen=$!
for _ in $(seq 100); do [ ! -s "$work/display" ] || break; sleep 0.1; done
[ -s "$work/display" ] || { echo "仮想の画面が始まりません"; exit 1; }
DISPLAY=":$(tr -d '\n' < "$work/display")"
export DISPLAY WEBKIT_DISABLE_COMPOSITING_MODE=1

uses_app() {
  local store="$1" state="$2" start="$3" place="$4" port status=0
  for _ in $(seq 100); do ! grep -q '^port ' "$place/asked" || break; sleep 0.1; done
  port=$(sed -n 's/^port //p' "$place/asked")
  [ -n "$port" ] || { echo "にせのストアが始まりません"; return 1; }
  local settings=(HOME="$place/home" HONDANA_LIVE_CHECK="$store" HONDANA_LIVE_CHECK_GROWS=1 HTTPS_PROXY="http://127.0.0.1:$port")
  settings+=(https_proxy="http://127.0.0.1:$port" http_proxy="http://127.0.0.1:$port")
  [ "$state" = "in" ] || settings+=(HONDANA_LIVE_CHECK_SIGNED_OUT=1)
  [ "$state:$start" != "in:reached" ] || settings+=(HONDANA_LIVE_CHECK_LOGIN_ENDS=1)
  [ "$start" = "reached" ] || settings+=(HONDANA_LIVE_CHECK_UNREACHABLE=1)
  env "${settings[@]}" timeout "$longest" "$app" > "$place/said" 2> "$place/errors" || status=$?
  [ "$status" -eq 0 ] || { echo "終了コード $status"; return 1; }
  grep -qx "live-check update ok" "$place/said" || { echo "最新バージョンの確認が終わっていません"; return 1; }
  grep -qx "live-check $store ok" "$place/said" || { echo "$store の確認が終わっていません"; return 1; }
  ! grep '^unknown ' "$place/asked" || { echo "決めていない通信があります"; return 1; }
  grep -q '^known ' "$place/asked" || { echo "にせのストアに届いていません"; return 1; }
}

try() {
  local place="$work/$1-$2-$3" server began=$SECONDS why
  mkdir -p "$place/home"
  node e2e/fake-stores.ts "$work" "$2" > "$place/asked" 2>&1 &
  server=$!
  if why=$(uses_app "$1" "$2" "$3" "$place"); then
    echo "ok   $1 ログイン$2 $3（$((SECONDS - began))秒）" > "$place/result"
  else
    { echo "失敗 $1 ログイン$2 $3: $why"; cat "$place/said" "$place/asked"; tail -5 "$place/errors"; } > "$place/result" 2>&1
  fi
  kill "$server"
}

runs=0
for store in kindle kobo honto; do
  for state in in out; do
    try "$store" "$state" reached &
    runs=$((runs + 1))
  done
done
try kobo in unreached &
runs=$((runs + 1))
for job in $(jobs -p); do [ "$job" = "$screen" ] || wait "$job" || true; done
cat "$work"/*/result
[ "$(grep -l '^ok ' "$work"/*/result | wc -l)" -eq "$runs" ] || { echo "にせのストアでの確認に失敗した所があります"; exit 1; }
