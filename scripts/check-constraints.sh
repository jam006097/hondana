#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
fail=0
report() { echo "制約違反: $1"; fail=1; }

sources=$(git ls-files --cached --others --exclude-standard -- 'crates/*.rs' 'bookmarklet/*.js')

comment_hits=$(grep -nE '^\s*(//|/\*)|[;{},]\s+//' $sources || true)
[ -z "$comment_hits" ] || report "コメントは禁止。名前・型・テストで意図を表す。
$comment_hits"

domain_deps=$(sed -n '/^\[dependencies\]/,/^\[/p' crates/domain/Cargo.toml | grep -vE '^\[|^\s*$' || true)
[ -z "$domain_deps" ] || report "domain は外部クレートに依存できない: $domain_deps"

testkit_use=$(grep -lE 'hondana-testkit' crates/*/Cargo.toml | while read -r f; do sed -n '/^\[dependencies\]/,/^\[/p' "$f" | grep -q 'hondana-testkit' && echo "$f"; done || true)
[ -z "$testkit_use" ] || report "testkit はテスト専用。[dev-dependencies] にだけ書く: $testkit_use"

app_deps=$(sed -n '/^\[dependencies\]/,/^\[/p' crates/application/Cargo.toml | grep -vE '^\[|^\s*$|^hondana-domain' || true)
[ -z "$app_deps" ] || report "application は domain 以外に依存できない: $app_deps"

for crate in domain application; do
  upward=$(grep -nE 'hondana-(adapters|web)' crates/$crate/Cargo.toml || true)
  [ -z "$upward" ] || report "$crate から外側の層へ依存している: $upward"
done
upward=$(grep -nE 'hondana-web' crates/adapters/Cargo.toml || true)
[ -z "$upward" ] || report "adapters から web へ依存している: $upward"

banned_crates='reqwest|hyper|ureq|surf|gloo-net|isahc|attohttpc|sentry|posthog|segment|analytics'
crate_hits=$(grep -nE "^($banned_crates)\b" crates/*/Cargo.toml || true)
[ -z "$crate_hits" ] || report "通信・解析のクレートは使わない（情報を外へ送らない）: $crate_hits"

network_hits=$(grep -nE 'fetch\(|XMLHttpRequest|WebSocket|sendBeacon|EventSource|navigator\.sendBeacon|Request::new' crates/*/src/*.rs crates/*/src/**/*.rs 2>/dev/null || true)
[ -z "$network_hits" ] || report "アプリから通信しない: $network_hits"

secret_hits=$(grep -niE 'password|passwd|パスワード|credential|cookie' crates/*/src/*.rs crates/*/src/**/*.rs bookmarklet/*.js 2>/dev/null | grep -vE 'document\.cookie' || true)
[ -z "$secret_hits" ] || report "パスワードや認証情報を扱うコードは書かない: $secret_hits"

cookie_hits=$(grep -nE 'document\.cookie|localStorage\.(setItem|getItem)' bookmarklet/*.js 2>/dev/null || true)
[ -z "$cookie_hits" ] || report "ブックマークレットはCookieや保存領域に触れない: $cookie_hits"

storage_hits=$(grep -lE 'local_storage|localStorage|indexed_db|IndexedDb' crates/*/src/*.rs crates/*/src/**/*.rs 2>/dev/null | grep -v 'crates/web/src/device_storage.rs' || true)
[ -z "$storage_hits" ] || report "端末への保存は crates/web/src/device_storage.rs だけで行う: $storage_hits"

allow_hits=$(grep -nE '#!?\[(allow|expect)\(' $(git ls-files --cached --others --exclude-standard -- 'crates/*/src/*.rs' 'crates/*/src/**/*.rs') || true)
[ -z "$allow_hits" ] || report "製品コードで lint を黙らせない。設計を直す: $allow_hits"

ui_logic_hits=$(grep -nE 'format!\(|normalize_text|dedupe_key|\.sort(_by|_unstable)?\(' crates/web/src/*.rs || true)
[ -z "$ui_logic_hits" ] || report "web はUIの結線だけ。文言・並べ替え・判定は adapters::presenter か domain に置く: $ui_logic_hits"

for_key_hits=$(grep -nE 'enumerate\(\)' crates/web/src/*.rs || true)
[ -z "$for_key_hits" ] || report "一覧のキーに位置を使わない。中身が変わっても再描画されなくなる。カードのモデルそのものをキーにする: $for_key_hits"

remote_code_hits=$(grep -nE "createElement\(['\"]script|import\(|eval\(|new Function|Function\(|fetch\(['\"]https?:|XMLHttpRequest|sendBeacon|WebSocket" bookmarklet/*.js 2>/dev/null || true)
[ -z "$remote_code_hits" ] || report "ブックマークレットは外部のコードを読み込まず、ストアと同じオリジン以外へ通信しない（ストアのログイン状態で動くため）: $remote_code_hits"

target_origin_hits=$(grep -nE "postMessage\([^)]*['\"]\*['\"]" bookmarklet/*.js crates/*/src/*.rs 2>/dev/null || true)
[ -z "$target_origin_hits" ] || report "postMessage の送り先に '*' を使わない。アプリのオリジンを指定する: $target_origin_hits"

write_sql_hits=$(grep -niE '\b(insert|update|delete|drop|alter|attach|replace into|create|vacuum|pragma)\b' crates/local-sources/src/*.rs 2>/dev/null | grep -viE '^\S+:\s*use ' || true)
[ -z "$write_sql_hits" ] || report "公式アプリの手元データは読むだけ。書き込み・変更のSQLは書かない: $write_sql_hits"

sqlite_hits=$(grep -lE '^rusqlite' crates/*/Cargo.toml | grep -v 'crates/local-sources/' || true)
[ -z "$sqlite_hits" ] || report "SQLite を開くのは crates/local-sources だけ: $sqlite_hits"

plugin_hits=$(grep -nE '^tauri-plugin-(shell|fs|http|sql|store|updater|websocket|upload)' crates/desktop/Cargo.toml 2>/dev/null || true)
[ -z "$plugin_hits" ] || report "デスクトップ版にファイル操作・通信・シェルの Tauri プラグインを入れない: $plugin_hits"

if grep -q 'open_url' crates/desktop/src/*.rs 2>/dev/null && ! grep -q 'official_store_link' crates/desktop/src/*.rs; then
  report "デスクトップ版で外部リンクを開く前に official_store_link で公式ページか確かめる"
fi

exit $fail
