#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
fail=0
report() { echo "制約違反: $1"; fail=1; }

sources=$(git ls-files --cached --others --exclude-standard -- 'crates/*.rs' '*.ts')
capabilities=$(find crates/desktop/capabilities -type f)
[ "$capabilities" = "crates/desktop/capabilities/default.json" ] || report "窓の権限は capabilities/default.json の1つだけにする（ストアのログイン窓に権限を与えない）: $capabilities"
grep -q '"webviews"' $capabilities && report "ストアのログイン窓に権限を与えない（webviews を使わない）"
! grep -q '"capabilities"' crates/desktop/tauri*.conf.json || report "窓の権限は capabilities/default.json の1つだけにする（tauri.conf.json に書かない）"
store_scripts=$(git ls-files --cached --others --exclude-standard -- 'store-scripts/*.ts' 'store-scripts/*.js' | grep -v '\.test\.ts$')
product_sources=$(git ls-files --cached --others --exclude-standard -- 'crates/*/src/*.rs')

comment_hits=$(grep -nE '^\s*(//|/\*)|[;{},]\s+//' $sources || true)
[ -z "$comment_hits" ] || report "コメントは禁止。名前・型・テストで意図を表す。
$comment_hits"

handwritten_js=$(git ls-files --cached --others --exclude-standard -- '*.js' '*.cjs' '*.mjs' '*.jsx' | grep -vE '^store-scripts/built/' || true)
[ -z "$handwritten_js" ] || report "JavaScript は書かない。TypeScript で書く（store-scripts/built は自動で作る物だけ）: $handwritten_js"

domain_deps=$(sed -n '/^\[dependencies\]/,/^\[/p' crates/domain/Cargo.toml | grep -vE '^\[|^\s*$' || true)
[ -z "$domain_deps" ] || report "domain は外部クレートに依存できない: $domain_deps"

testkit_use=$(grep -lE 'hondana-testkit' crates/*/Cargo.toml | while read -r f; do grep -q 'hondana-testkit' <<<"$(sed -n '/^\[dependencies\]/,/^\[/p' "$f")" && echo "$f"; done || true)
[ -z "$testkit_use" ] || report "testkit はテスト専用。[dev-dependencies] にだけ書く: $testkit_use"

app_deps=$(sed -n '/^\[dependencies\]/,/^\[/p' crates/application/Cargo.toml | grep -vE '^\[|^\s*$|^hondana-domain' || true)
[ -z "$app_deps" ] || report "application は domain 以外に依存できない: $app_deps"

node scripts/layers.ts || fail=1
bans=$(cargo deny --offline --log-level error check bans 2>&1) || report "使わないクレートを入れない（理由は deny.toml）:
$bans"



secret_hits=$(grep -niE 'password|passwd|パスワード|credential|cookie' $product_sources $store_scripts 2>/dev/null | grep -vE 'document\.cookie' || true)
[ -z "$secret_hits" ] || report "パスワードや認証情報を扱うコードは書かない: $secret_hits"



bridge_hits=$(grep -lE '__TAURI|plugin:' $product_sources 2>/dev/null | grep '^crates/web/' | grep -v '^crates/web/src/desktop_bridge.rs$' || true)
[ -z "$bridge_hits" ] || report "画面からデスクトップの機能を呼ぶのは crates/web/src/desktop_bridge.rs だけにする: $bridge_hits"

allow_hits=$(grep -nE '#!?\[(allow|expect)\(' $product_sources || true)
[ -z "$allow_hits" ] || report "製品コードで lint を黙らせない。設計を直す: $allow_hits"


for shell_main in crates/web/src/main.rs crates/desktop/src/main.rs; do
  grep -qx '#!\[deny(clippy::non_ascii_literal, non_ascii_idents)\]' "$shell_main" || report "画面の文言は adapters::presenter に置く。web と desktop に日本語を書かない（$shell_main の non_ascii_literal を外さない）"
done







remote_ipc_hits=$(grep -lE '"remote"' $capabilities 2>/dev/null || true)
[ -z "$remote_ipc_hits" ] || report "ストアのページ（外部のサイト）からアプリのコマンドを呼べるようにしない: $remote_ipc_hits"

store_window_grants=$(node -e 'const fs=require("fs");for(const f of process.argv.slice(1)){const w=(JSON.parse(fs.readFileSync(f,"utf8")).windows||[]);w.filter((n)=>n.startsWith("store-")||n.includes("*")).forEach((n)=>console.log(f+": "+n));}' $capabilities 2>/dev/null || true)
[ -z "$store_window_grants" ] || report "ストアのログイン窓に権限を与えない: $store_window_grants"

only_main_hits=$(node -e 'const fs=require("fs");for(const f of process.argv.slice(1)){const w=(JSON.parse(fs.readFileSync(f,"utf8")).windows||[]);if(JSON.stringify(w)!==JSON.stringify(["main"]))console.log(f+": "+JSON.stringify(w));}' $capabilities 2>/dev/null || true)
[ -z "$only_main_hits" ] || report "アプリのコマンドを呼べるのは main の窓だけ。ほかの窓（ストア・読む窓・今後足す窓）に権限を広げない: $only_main_hits"

if [ -f crates/desktop/build.rs ] && ! grep -q 'AppManifest' crates/desktop/build.rs; then
  report "デスクトップ版のコマンドは AppManifest で宣言し、画面ごとに許可する（宣言しないと全部の窓から呼べる）"
fi

init_script_hits=$(grep -rnE 'initialization_script|on_page_load|on_navigation' crates/desktop/src 2>/dev/null || true)
[ -z "$init_script_hits" ] || report "ストアの窓に常駐のスクリプトを入れない。JS は「読み込む」を押した時に本棚のオリジンでだけ動かす（ログインページで動かさない）: $init_script_hits"

for workflow in .github/workflows/*.yml; do
  [ -f "$workflow" ] || continue
  grep -q '^permissions:' "$workflow" || report "GitHub Actions は権限を最小に絞る（permissions を書く）: $workflow"
  grep -q 'timeout-minutes:' "$workflow" || report "GitHub Actions の無料枠を守るため、ジョブに timeout-minutes を付ける: $workflow"
  ! grep -q 'secrets\.' "$workflow" || report "GitHub Actions で秘密情報を使わない（ADR-0002）: $workflow"
  unpinned=$(grep -nE '^\s*-?\s*uses:\s*[^.[:space:]]' "$workflow" | grep -vE '@[0-9a-f]{40}( |$)' || true)
  [ -z "$unpinned" ] || report "GitHub Actions の外部の部品はコミットの値（40桁）で固定する（ADR-0038）: $workflow
$unpinned"
  ! grep -qE 'pull_request_target|workflow_run' "$workflow" || report "外部からの PR で書き込み権限や秘密に届くきっかけ（pull_request_target・workflow_run）を使わない（ADR-0038）: $workflow"
  ! grep -qE ':\s*write\b|write-all' "$workflow" || report "GitHub Actions に書き込み権限を渡さない（ADR-0038）: $workflow"
  [ "$(grep -c 'actions/checkout@' "$workflow")" = "$(grep -c 'persist-credentials: false' "$workflow")" ] || report "checkout は persist-credentials: false にして、ジョブの中に書き込みの鍵を残さない（ADR-0038）: $workflow"
done


other_types=$(git ls-files --cached --others --exclude-standard -- '*.mts' '*.cts' '*.tsx')
[ -z "$other_types" ] || report "TypeScript は .ts だけにする（検査がほかの拡張子を読まないため）: $other_types"
unchecked_links=$(grep -rlE 'open_url|open_path|OpenerExt' crates/desktop/src | grep -v live_check | xargs grep -L 'official_store_link' || true)
if [ -n "$unchecked_links" ]; then
  report "デスクトップ版で外部リンクを開く前に official_store_link で公式ページか確かめる"
fi

secret_key_hits=$(git grep --untracked -lE 'dW50cnVzdGVkIGNvbW1lbnQ6IHJzaWduIGVuY3J5cHRlZCBz|TAURI_SIGNING_PRIVATE_KEY=[^"$]' -- ':!scripts/check-constraints.sh' ':!scripts/check-constraints-selftest.sh' 2>/dev/null || true)
[ -z "$secret_key_hits" ] || report "更新の署名用の秘密鍵をリポジトリに置かない（Ki の Mac の ~/.tauri だけ）: $secret_key_hits"

key_file_hits=$(git ls-files --cached --others --exclude-standard | grep -E '\.key$' || true)
[ -z "$key_file_hits" ] || report "鍵のファイルをリポジトリに置かない: $key_file_hits"

updater_dangerous=$(grep -nE '"(dangerous[A-Za-z]*|allowDowngrades)"' crates/desktop/tauri.conf.json 2>/dev/null || true)
[ -z "$updater_dangerous" ] || report "更新の安全確認を外さない: $updater_dangerous"

gnu_only_hits=$(grep -nE 'cp --parents|sed -i|readlink -f|grep -[a-zA-Z]*P' scripts/*.sh | grep -vE '^scripts/check-constraints(-selftest)?\.sh:' || true)
[ -z "$gnu_only_hits" ] || report "スクリプトは Mac でも動く書き方にする（Linux 専用の cp --parents・sed -i・readlink -f・grep -P を使わない）: $gnu_only_hits"

live_check_hits=$(grep -B1 -nE '^mod live_check;|live_check::' crates/desktop/src/main.rs | grep -cE 'cfg\(debug_assertions\)' || true)
[ "$live_check_hits" -eq 2 ] || report "実物確認のしくみは開発用ビルドだけに入れる（#[cfg(debug_assertions)] を外さない）"
env_reads=$(grep -rnE 'env::var' crates/desktop/src | grep -vE '/live_check(\.rs:|/)' || true)
[ "$(grep -cF 'cfg!(debug_assertions) && std::env::var_os(what)' <<<"$env_reads")" -eq 1 ] && [ "$(wc -l <<<"$env_reads")" -eq 1 ] || report "ログインなしで始める切り替えは開発用ビルドだけに入れる（環境変数は checking.rs だけで読む）: $env_reads"
grep -qx 'warnings = { level = "deny", priority = -1 }' Cargo.toml || report "静的解析の警告はエラーとして扱う（Cargo.toml の warnings = deny を外さない）"
unlinted=$(for f in crates/*/Cargo.toml; do grep -qx 'workspace = true' <<<"$(grep -A1 '^\[lints\]' "$f")" || echo "$f"; done)
[ -z "$unlinted" ] || report "どの部品も workspace の lint を使う: $unlinted"
[ "$(grep -c -- '-- -D warnings' scripts/verify.sh)" -eq 3 ] || report "静的解析の警告はエラーとして扱う（verify.sh の -D warnings を外さない）"
grep -qE '^[^#]*cargo clippy --release -p hondana-desktop' scripts/verify.sh || report "配布用の設定でもデスクトップ版を検査する（verify.sh の cargo clippy --release。開発版でしか使わない物が配布用のビルドを止める）"
grep -q -- '--max-warnings 0' scripts/typescript.sh || report "静的解析の警告はエラーとして扱う（typescript.sh の --max-warnings 0 を外さない）"
grep -q -- 'shellcheck --severity=warning' scripts/shell-lint.sh && grep -q 'shell-lint.sh' scripts/verify.sh || report "静的解析の警告はエラーとして扱う（シェルの検査を外さない）"
renamed_crates=$(grep -rnE 'package *= *"hondana' Cargo.toml crates/*/Cargo.toml || true)
[ -z "$renamed_crates" ] || report "自分のクレートに別名を付けない（層の検査から隠れるため）: $renamed_crates"
idle_groups=$(sed -nE 's/^([a-z]+)\(\) *\{.*/\1/p' scripts/verify.sh | while read -r name; do grep -qE "^at_once .*\b$name\b" scripts/verify.sh || [ "$name" = group ] || echo "$name"; done)
[ -z "$idle_groups" ] || report "verify.sh から検査を外さない（動かしていない組）: $idle_groups"
missing_steps=$(for step in check-constraints check-constraints-selftest limits shell-lint typescript release-desktop-selftest build-site-selftest coverage e2e fake-store-check speed licenses live-check-status; do grep -q "bash scripts/$step.sh" scripts/verify.sh || echo "$step"; done)
[ -z "$missing_steps" ] || report "verify.sh から検査を外さない: $missing_steps"
grep -q 'CFFIXED_USER_HOME=' scripts/shell-check.sh || report "Mac の確認で、ふだんの本棚のデータを使わない（shell-check.sh の CFFIXED_USER_HOME を外さない）"
grep -q -- '-Wall -Wextra -Werror' scripts/shell-check.sh || report "静的解析の警告はエラーとして扱う（shell-check.sh の clang の -Werror を外さない）"
grep -qE 'CFFIXED_USER_HOME=.*HONDANA_UPDATE_CHECK=1' scripts/update-check.sh || report "更新の確認で、ふだんの本棚のデータを使わない（update-check.sh の CFFIXED_USER_HOME を外さない）"
grep -q 'CFFIXED_USER_HOME=.*HONDANA_PRESS_UPDATE=1' scripts/published-update-check.sh || report "更新の確認で、ふだんの本棚のデータを使わない（published-update-check.sh の CFFIXED_USER_HOME を外さない）"
grep -qE '^[^#]*update-check.sh' scripts/release-desktop.sh || report "更新して再起動するところを本物で確かめるまで版を作り終えない（release-desktop.sh で update-check.sh を呼ぶ）"
grep -qE '^[^#]*proven.sh' scripts/deploy-updates.sh || report "更新の実物確認が済んだ版だけを公開する（deploy-updates.sh の proven の確認を外さない）"
grep -qE '^[^#]*proof-check.sh' scripts/release-desktop.sh || report "確かめていない所が残る版を作らない（release-desktop.sh で proof-check.sh を呼ぶ）"
grep -qE '^[^#]*paired-tests.sh' scripts/pre-commit.sh || report "機能とテストをセットにする確認を外さない（pre-commit.sh の paired-tests.sh）"
grep -q 'live-check-status.sh --release' scripts/release-desktop.sh || report "実物確認が済むまで新しい版を作らない（release-desktop.sh で live-check-status.sh を呼ぶ）"

build_hook=$(sed -nE 's/.*"beforeBuildCommand": "bash ([^"]+)".*/\1/p' crates/desktop/tauri.conf.json)
[ -n "$build_hook" ] && [ -f "crates/$build_hook" ] || report "版作りの beforeBuildCommand は crates/ から見た場所で書く（Tauri は crates/desktop の1つ上で動かす）: $build_hook"

grep -q 'pubkey.*crates/desktop/updater.pub' scripts/release-desktop.sh && grep -q 'HONDANA_BUNDLE_CONFIG=.*pubkey' scripts/release-desktop.sh || report "版作りに公開鍵（crates/desktop/updater.pub）を渡す（渡さないと更新の署名で止まる）"

personal_hits=$(grep -nE '<form|<input[^>]*type="?(email|tel)|メールアドレスを(書|入力|登録)' site-draft/*.html || true)
[ -z "$personal_hits" ] || report "配布ページで人の個人情報（メールアドレスなど）を集めない（ADR-0029）: $personal_hits"

requirement_tests=$(grep -E '^\| [A-Z][0-9]+ ' docs/domain/*.md 2>/dev/null | grep -oE '`[a-z0-9]+(_[a-z0-9]+){2,}`' | tr -d '`' | sort -u || true)
for requirement_test in $requirement_tests; do
  grep -rqE "fn ${requirement_test}\(" crates/*/tests || report "docs/domain の要件が指すテストが無い: $requirement_test"
done

exit $fail
