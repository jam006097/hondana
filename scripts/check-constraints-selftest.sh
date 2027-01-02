#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir "$work/clean" "$work/before" "$work/said"
git ls-files -co --exclude-standard -z | { xargs -0 ls -d 2>/dev/null || true; } | tar -T - -cf - | tar -xf - -C "$work/clean"
ln -s "$PWD/node_modules" "$work/clean/node_modules"
(cd "$work/clean" && git init -q && git add -A >/dev/null)
at_once=$(($(nproc) / 2 + 1))
count=0

for script in check-constraints limits typescript shell-lint proof-check; do
  (cd "$work/clean" && bash "scripts/$script.sh" > "$work/before/$script.sh" 2>&1 || true) &
done
wait

expect() { expect_from check-constraints.sh "$@"; }
expect_limit() { expect_from limits.sh "$@"; }
expect_typescript() { expect_from typescript.sh "$@"; }

told_by() {
  local script="$1" name="$2" expected="$3" plant="$4" place="$5" out
  if grep -qF "$expected" "$work/before/$script"; then
    echo "失敗 $name: 何も変えなくても「$expected」が出る"
    return
  fi
  cp -R "$work/clean" "$place"
  out=$(cd "$place" && { eval "$plant" && git add -A >/dev/null; } 2>&1 && { bash "scripts/$script" 2>&1 || true; })
  rm -rf "$place"
  if grep -qF "$expected" <<<"$out"; then
    echo "ok   $name"
  else
    echo "失敗 $name: 「$expected」が出なかった"
  fi
}

expect_from() {
  count=$((count + 1))
  while [ "$(jobs -rp | wc -l)" -ge "$at_once" ]; do wait -n || true; done
  told_by "$@" "$work/case-$count" > "$work/said/$(printf %03d "$count")" &
}

expect "配布ページでメールアドレスを集める" "人の個人情報（メールアドレスなど）を集めない" "perl -pi -e 's#</body>#<p>お知らせがほしい方はメールアドレスを書いてください</p></body>#' site-draft/index.html"
expect "配布用の設定の検査を外す" "配布用の設定でもデスクトップ版を検査する" "perl -ni -e 'print unless /clippy --release -p hondana-desktop/' scripts/verify.sh"
expect "コメント" "コメントは禁止" "echo '// note' >> crates/domain/src/text.rs"
expect "lintを黙らせる" "lint を黙らせない" "echo '#[allow(dead_code)] fn f() {}' >> crates/domain/src/text.rs"
expect "パスワードの語" "パスワードや認証情報" "echo 'fn password() {}' >> crates/adapters/src/import.rs"
expect "公式ページの確認なし" "official_store_link で公式ページか確かめる" "perl -pi -e 's/official_store_link/any_link/g' crates/desktop/src/store_pages.rs"
expect "外部ページの権限" "ストアのページ（外部のサイト）から" "perl -pi -e 's/\"identifier\"/\"remote\": {\"urls\": [\"https:\\/\\/x\"]}, \"identifier\"/' crates/desktop/capabilities/default.json"
expect "ストアの窓に権限" "ストアのログイン窓に権限を与えない" "node -e 'const f=\"crates/desktop/capabilities/default.json\";const fs=require(\"fs\");const c=JSON.parse(fs.readFileSync(f));c.windows.push(\"store-kindle\");fs.writeFileSync(f,JSON.stringify(c,null,2))'"
expect "main 以外の窓に権限" "main の窓だけ" "node -e 'const f=\"crates/desktop/capabilities/default.json\";const fs=require(\"fs\");const c=JSON.parse(fs.readFileSync(f));c.windows.push(\"reader\");fs.writeFileSync(f,JSON.stringify(c,null,2))'"
expect "AppManifest なし" "AppManifest で宣言し" "perl -pi -e 's/AppManifest/Manifest/g' crates/desktop/build.rs"
expect "常駐スクリプト" "常駐のスクリプトを入れない" "echo 'fn f() { initialization_script(); }' >> crates/desktop/src/main.rs"
expect "奥のフォルダの常駐スクリプト" "常駐のスクリプトを入れない" "echo 'fn f() { initialization_script(); }' >> crates/desktop/src/live_check/screen.rs"
expect "ワークフローの時間上限" "timeout-minutes を付ける" "perl -ni -e 'print unless /timeout-minutes/' .github/workflows/security-audit.yml"
expect "ワークフローの秘密情報" "秘密情報を使わない" "echo '      - run: echo \${{ secrets.X }}' >> .github/workflows/security-audit.yml"
expect "固定していない部品" "コミットの値（40桁）で固定する" "perl -pi -e 's/install-action\@[0-9a-f]{40}/install-action\@v2/' .github/workflows/security-audit.yml"
expect "外部PRの書き込みきっかけ" "pull_request_target" "perl -pi -e 's/^  pull_request:/  pull_request_target:/' .github/workflows/security-audit.yml"
expect "書き込み権限" "書き込み権限を渡さない" "perl -pi -e 's/contents: read/contents: write/' .github/workflows/security-audit.yml"
expect "checkout の鍵" "persist-credentials: false" "perl -ni -e 'print unless /persist-credentials/' .github/workflows/security-audit.yml"
expect "秘密鍵" "秘密鍵をリポジトリに置かない" "echo 'dW50cnVzdGVkIGNvbW1lbnQ6IHJzaWduIGVuY3J5cHRlZCBzZWNyZXQga2V5' > crates/desktop/updater.pub"
expect "更新の安全確認を外す" "更新の安全確認を外さない" "perl -pi -e 's/\"requireSignedVersion\"/\"dangerousAcceptInvalidCerts\": true, \"requireSignedVersion\"/' crates/desktop/tauri.conf.json"

expect "要件が指すテスト" "docs/domain の要件が指すテストが無い" "perl -pi -e 's/fn a_single_volume_stays_a_plain_book/fn renamed/' crates/domain/tests/grouping.rs"
expect "配布版に実物確認" "実物確認のしくみは開発用ビルドだけ" "perl -ni -e 'print unless /^\\#\\[cfg\\(debug_assertions/' crates/desktop/src/main.rs"
expect "配布版にログインなしの切り替え" "開発用ビルドだけに入れる" "perl -pi -e 's/cfg!\\(debug_assertions\\) && //' crates/desktop/src/checking.rs"
expect "実物確認なしの版作り" "実物確認が済むまで新しい版を作らない" "perl -ni -e 'print unless /live-check-status/' scripts/release-desktop.sh"
expect "版作りのスクリプトの場所" "beforeBuildCommand は crates/ から見た場所" "perl -pi -e 's#bash ../scripts/#bash ../../scripts/#' crates/desktop/tauri.conf.json"
expect "版作りの公開鍵" "版作りに公開鍵" "perl -ni -e 'print unless /HONDANA_BUNDLE_CONFIG=/' scripts/release-desktop.sh"
expect "Linux専用の書き方" "Mac でも動く書き方にする" "echo 'cp --parents a b' >> scripts/e2e.sh"

expect "手書きのJavaScript" "JavaScript は書かない" "echo 'x()' > e2e/x.cjs"
expect "TypeScriptのコメント" "コメントは禁止" "echo '// note' >> store-scripts/entry/run.ts"
expect "ストアの窓のCookie" "パスワードや認証情報" "echo 'cookie' >> store-scripts/stores/honto/shelf-page.ts"
expect_limit "長い行" "1行は80桁まで" "echo 'const WIDE_LINE_WIDE_LINE_WIDE_LINE: [&str; 3] = [\"aaaaaaaaaa\", \"bbbbbbbbbbbb\", \"c\"];' >> crates/domain/src/text.rs"
expect_limit "複雑な関数" "複雑さ（循環的複雑度）は7まで" "echo 'fn f(n: u8) -> u8 { match n { 1 => 1, 2 => 2, 3 => 3, 4 => 4, 5 => 5, 6 => 6, 7 => 7, 8 => 8, _ => 0 } }' >> crates/domain/src/text.rs"
expect_limit "24行をゆるめる" "24行まで" "perl -pi -e 's/= 24/= 240/' clippy.toml"
long_function=$(printf 'export function long(n: number) {\\n'; printf '  console.log(n);\\n%.0s' $(seq 23); printf '}\\n')
branchy='export const pick = (n: number) => n === 1 ? 1 : n === 2 ? 2 : n === 3 ? 3 : n === 4 ? 4 : n === 5 ? 5 : n === 6 ? 6 : n === 7 ? 7 : 8;'
expect_typescript "長い関数" "max-lines-per-function" "printf '$long_function' > e2e/x.ts"
expect_typescript "TypeScriptの複雑な関数" "complexity" "echo '$branchy' > e2e/x.ts"
expect_typescript "型の間違い" "error TS" "echo 'export const n: number = \"x\";' > e2e/x.ts"
expect_typescript "作り直していないJS" "元の TypeScript と違います" "echo 'x()' >> store-scripts/built/look.js"
expect_limit "TypeScriptの上限をゆるめる" "複雑さは7まで" "perl -pi -e 's/MOST_BRANCHES = 7/MOST_BRANCHES = 9/' eslint.config.ts"
expect_limit "複雑さをゆるめる" "複雑さは7まで" "perl -pi -e 's/^most_branches=7/most_branches=70/' scripts/limits.sh"
expect_limit "測る道具が落ちる" "複雑さを測れませんでした" "perl -pi -e 's/\\(lizard/(false/' scripts/limits.sh"
expect_limit "部品ごとの設定" "部品ごとに置かない" "echo 'max_width = 200' > crates/rustfmt.toml"
expect_limit "web の上限を緩める" "clippy.toml の行を全部書く" "perl -pi -e 's/= 24/= 60/' crates/web/clippy.toml"
expect_limit "lint をまとめて外す" "行数の上限を外さない" "echo '#![allow(clippy::pedantic)]' >> crates/domain/tests/grouping.rs"
expect_limit "カバレッジをゆるめる" "カバレッジは90%以上" "perl -pi -e 's/least=90/least=50/' scripts/coverage.sh"
expect_limit "テストで行数の上限を外す" "行数の上限を外さない" "echo '#![allow(clippy::too_many_lines)]' >> crates/domain/tests/grouping.rs"
expect_limit "測る道具が無い" "複雑さを測れませんでした" "perl -pi -e 's/\\(lizard/(no-such-lizard/' scripts/limits.sh"
expect_typescript "ゆるい比べ方" "deepEqual で比べる" "echo 'import a from \"node:assert/strict\"; a.partialDeepStrictEqual([], []);' > e2e/x.ts"
expect_typescript "ゆるい比べ方の取り込み" "deepEqual で比べる" "echo 'import { partialDeepStrictEqual } from \"node:assert/strict\"; partialDeepStrictEqual([], []);' > e2e/x.ts"
expect_limit "80桁をゆるめる" "max_width は 80" "perl -pi -e 's/= 80/= 800/' rustfmt.toml"

expect "警告を見逃す（Rust）" "警告はエラーとして扱う" "perl -ni -e 'print unless /^warnings = /' Cargo.toml"
expect "警告を見逃す（clippy）" "警告はエラーとして扱う" "perl -pi -e 's/ -- -D warnings//' scripts/verify.sh"
expect "警告を見逃す（TypeScript）" "警告はエラーとして扱う" "perl -pi -e 's/--max-warnings 0//' scripts/typescript.sh"
expect "警告を見逃す（シェル）" "警告はエラーとして扱う" "perl -ni -e 'print unless /shell-lint/' scripts/verify.sh"
expect_from shell-lint.sh "シェルの警告" "SC2034" "printf '#!/usr/bin/env bash\\nunused=1\\n' > scripts/x.sh"
expect "更新の実物確認を外す" "版を作り終えない" "perl -ni -e 'print unless /update-check/' scripts/release-desktop.sh"
expect "実物確認なしの公開" "済んだ版だけを公開する" "perl -ni -e 'print unless /proven/' scripts/deploy-updates.sh"
expect "確かめていない版作り" "残る版を作らない" "perl -ni -e 'print unless /proof-check/' scripts/release-desktop.sh"
expect "テストなしの機能" "セットにする確認を外さない" "perl -ni -e 'print unless /paired-tests/' scripts/pre-commit.sh"
expect_from proof-check.sh "確かめていない所" "確かめていない所が残っています" "echo '- 本物では試していない' > docs/reviews/2099-01-01-x.md"
expect_from proof-check.sh "試していませんと書いた版" "確かめていない所が残っています" "echo '- 更新して再起動は、私の方では試していません' > docs/reviews/2099-01-01-x.md"
expect_from proof-check.sh "確かめられませんと書いた版" "確かめていない所が残っています" "echo '- 再起動は確かめられません' > docs/reviews/2099-01-01-x.md"
expect "奥のフォルダの切り替え" "開発用ビルドだけに入れる" "mkdir crates/desktop/src/deep && echo 'fn f() { std::env::var(\"X\"); }' > crates/desktop/src/deep/x.rs"
expect_from proof-check.sh "終わっていないテスト（1.0）" "テストが終わっていません" "printf '\\n## 新しい機能（1.0.0）\\n- [ ] まだ\\n' >> docs/test-list.md"
expect "警告を見逃す（clang）" "警告はエラーとして扱う" "perl -pi -e 's/ -Werror//' scripts/shell-check.sh"
expect "lint を使わない部品" "どの部品も workspace の lint を使う" "perl -0pi -e 's/\\[lints\\]\\nworkspace = true/[lints]\\nworkspace = false/' crates/domain/Cargo.toml"
expect "更新の確認でふだんのデータを使う" "ふだんの本棚のデータを使わない" "perl -pi -e 's/CFFIXED_USER_HOME=\\S+ //' scripts/update-check.sh"
expect "更新の確認でふだんのデータを使う（公開済みの版）" "ふだんの本棚のデータを使わない" "perl -pi -e 's/CFFIXED_USER_HOME=\\S+ //' scripts/published-update-check.sh"
expect_typescript "esbuild の警告" "esbuild の警告はエラーとして扱う" "echo 'console.log({ a: 1, a: 2 });' >> store-scripts/entry/look.ts"
expect_typescript "整形のずれ" "Code style issues" "echo 'export const n   =  1;' > e2e/x.ts"
expect_from proof-check.sh "終わっていないテスト" "テストが終わっていません" "printf '\\n## 新しい機能（0.9.9）\\n- [ ] まだ\\n' >> docs/test-list.md"

expect "内側から外側のクレートへの依存" "domain から adapters へは参照できません" "printf '\\n[dependencies.out]\\npath = \"../adapters\"\\n' >> crates/domain/Cargo.toml"
expect "application から画面への依存" "application から web へは参照できません" "perl -pi -e 's/^(\\[dependencies\\])/\$1\\nview = { path = \"..\\/web\" }/' crates/application/Cargo.toml"
expect "決めていないクレート" "置き場所が決まっていません（extra）" "mkdir crates/extra && echo '[package]' > crates/extra/Cargo.toml"
expect "決めていないモジュール" "置き場所が決まっていません（helpers）" "echo 'pub const N: u8 = 1;' > crates/desktop/src/helpers.rs"
expect "窓の判断から画面の文言への逆戻り" "presenter から desktop へは参照できません" "echo 'use crate::desktop::Probe;' >> crates/adapters/src/presenter/help.rs"
expect "土台からログインへの逆戻り" "windows から login へは参照できません" "echo 'use crate::login;' >> crates/desktop/src/windows.rs"
expect "domain の中の逆戻り" "text から library へは参照できません" "echo 'use crate::library::Library;' >> crates/domain/src/text.rs"
expect "名前のまとめ書き" "text から holding へは参照できません" "printf 'use crate::{\\n    holding::{Store, Holding},\\n};\\n' >> crates/domain/src/text.rs"
expect "ストアどうしの参照" "stores/kindle から store-scripts/stores/kobo へは参照できません" "echo 'import { koboSpec } from \"../kobo/shelf.ts\";' | tr '\"' \"'\" >> store-scripts/stores/kindle/shelf.ts"
expect "置き場所のないプログラム" "置き場所が決まっていません（store-scripts）" "echo 'export const n = 1;' > store-scripts/misc.ts"
expect "輪になった表" "輪になっています" "perl -pi -e 's/^  text: \\[\\],/  text: [\\x27library\\x27],/' scripts/layer-rules.ts"
expect "橋を通らない呼び出し" "desktop_bridge.rs だけにする" "echo 'const X: &str = \"plugin:app|version\";' >> crates/web/src/app/help.rs"

expect "配列の後ろに書いた依存" "desktop から application へは参照できません" "printf 'x = { version = \"1\", features = [\"a\"] }\\nhondana-application = { path = \"../application\" }\\n' >> crates/desktop/Cargo.toml"
expect "workspace で書いた依存" "desktop から application へは参照できません" "printf '[dependencies]\\nhondana-application = { workspace = true }\\n' >> crates/desktop/Cargo.toml"
expect "self から上へ戻る参照" "text から library へは参照できません" "echo 'use self::super::library::Library;' >> crates/domain/src/text.rs"
expect "別名で隠した参照" "見えない書き方です" "echo 'use crate as root;' >> crates/domain/src/text.rs"
expect "表のないクレートの新しいモジュール" "置き場所が決まっていません（extra）" "echo 'pub const N: u8 = 1;' > crates/application/src/extra.rs"
expect "別の拡張子の TypeScript" ".ts だけにする" "echo 'export const n = 1;' > store-scripts/shared/a.mts"
expect "奥のフォルダの窓の権限" "ストアのログイン窓に権限を与えない" "mkdir -p crates/desktop/capabilities/extra && echo '{\"windows\":[\"store-kindle\"]}' > crates/desktop/capabilities/extra/a.json"
expect "別の書き方で開くリンク" "official_store_link で公式ページか確かめる" "echo 'use tauri_plugin_opener::OpenerExt;' >> crates/desktop/src/menu.rs"

expect "にせのストアの確認を外す" "verify.sh から検査を外さない" "perl -pi -e 's/fake-store-check/true/' scripts/verify.sh"
expect "Mac の確認なしの版作り" "実物確認が済むまで新しい版を作らない" "perl -pi -e 's/ --release//' scripts/release-desktop.sh"
expect "Mac の確認でふだんのデータを使う" "ふだんの本棚のデータを使わない" "perl -pi -e 's/CFFIXED_USER_HOME=\\S+ //' scripts/shell-check.sh"

expect "toml の窓の権限" "default.json の1つだけ" "echo 'windows = [\"store-kindle\"]' > crates/desktop/capabilities/a.toml"
expect "webviews での権限" "webviews を使わない" "perl -pi -e 's/\"identifier\"/\"webviews\": [\"store-kindle\"], \"identifier\"/' crates/desktop/capabilities/default.json"
expect "設定に直接書いた権限" "tauri.conf.json に書かない" "perl -pi -e 's/\"version\"/\"capabilities\": [], \"version\"/' crates/desktop/tauri.conf.json"
expect "別名のクレート" "別名を付けない" "echo 'use_cases = { path = \"crates/application\", package = \"hondana-application\" }' >> Cargo.toml"
expect "組を動かさない" "動かしていない組" "perl -pi -e 's/^at_once stores/at_once/' scripts/verify.sh"

pairs() {
  local name="$1" wanted="$2" files="$3" got=0
  printf '%b' "$files" | bash scripts/paired-tests.sh >/dev/null || got=1
  count=$((count + 1))
  { [ "$got" -eq "$wanted" ] && echo "ok   $name" || echo "失敗 $name"; } > "$work/said/$(printf %03d "$count")"
}
pairs "製品コードだけの変更は止める" 1 "M\\tcrates/web/src/app.rs\\nM\\tREADME.md\\n"
pairs "ストアの窓のプログラムだけの変更は止める" 1 "M\\tstore-scripts/stores/kindle/shelf.ts\\n"
pairs "窓の権限だけの変更は止める" 1 "M\\tcrates/desktop/capabilities/default.json\\n"
pairs "テストを消しただけの変更は止める" 1 "M\\tcrates/web/src/app.rs\\nD\\te2e/login.test.ts\\n"
pairs "テスト付きの変更は通す" 0 "M\\tcrates/web/src/app.rs\\nM\\te2e/login.test.ts\\n"
pairs "文書だけの変更は通す" 0 "M\\tREADME.md\\n"

fingerprint() {
  local name="$1" wanted="$2" mode="$3" change="$4" place got=0
  count=$((count + 1))
  place="$work/case-$count"
  cp -R "$work/clean" "$place"
  (
    cd "$place"
    for made in kindle kobo honto mac-shell; do bash scripts/live-check-status.sh --record "$made"; done
    bash scripts/live-check-status.sh --release >/dev/null || exit 9
    eval "$change"
    bash scripts/live-check-status.sh $mode >/dev/null
  ) || got=$?
  rm -rf "$place"
  { [ "$got" -eq "$wanted" ] && echo "ok   $name" || echo "失敗 $name（$got）"; } > "$work/said/$(printf %03d "$count")"
}
fingerprint "読み方を変えたら本物のストアで確かめる" 1 "" "echo x >> store-scripts/built/collect-kindle.js"
fingerprint "指紋のファイルが無い時は済みにしない" 1 "" "rm crates/adapters/src/reading_place.rs; for made in kindle kobo honto; do bash scripts/live-check-status.sh --record \$made 2>/dev/null; done"
fingerprint "本を開く窓を変えたら版を出す前に本物で確かめる" 1 "--release" "echo x >> crates/desktop/src/book_opening.rs; bash scripts/live-check-status.sh --record mac-shell"
fingerprint "窓の設定を変えたら版を出す前に Mac で確かめる" 1 "--release" "perl -pi -e 's/withGlobalTauri/other/' crates/desktop/tauri.conf.json"
fingerprint "窓を変えても本物のストアは要らない" 0 "" "echo x >> crates/desktop/src/windows.rs"
fingerprint "窓を変えたら版を出す前に Mac で確かめる" 1 "--release" "echo x >> crates/desktop/src/windows.rs"
fingerprint "道具の版が変わったら版を出す前に Mac で確かめる" 1 "--release" "echo >> Cargo.lock"

expect "画面と保存のほかで web-sys" "使わないクレートを入れない" "perl -pi -e 's/^\\[dependencies\\]/[dependencies]\\nweb-sys = \"0.3\"/' crates/adapters/Cargo.toml"
expect "通信のクレート" "使わないクレートを入れない" "perl -pi -e 's/^\\[dependencies\\]/[dependencies]\\nreqwest = \"0.13\"/' crates/adapters/Cargo.toml"
expect "画面から通信のクレート" "使わないクレートを入れない" "perl -pi -e 's/^\\[dependencies\\]/[dependencies]\\ngloo-net = \"0.6\"/' crates/web/Cargo.toml"
expect "デスクトップ版の日本語の確認を外す" "web と desktop に日本語を書かない" "perl -ni -e 'print unless /non_ascii_literal/' crates/desktop/src/main.rs"
expect_typescript "ストアの窓の外部通信" "外部のコードを読み込まず" "echo 'void fetch(\"https://x.example\");' >> store-scripts/entry/run.ts"
expect_typescript "ストアの窓の外部通信（バッククォート）" "外部のコードを読み込まず" "echo 'void window.fetch(\`https://x.example\`);' >> store-scripts/entry/run.ts"
expect_typescript "ストアの窓で外のコードを動かす" "外部のコードを読み込まず" "echo 'void import(\"./look.ts\");' >> store-scripts/entry/run.ts"
expect_typescript "ストアの窓で保存領域" "Cookieや保存領域に触れない" "echo 'localStorage.clear();' >> store-scripts/entry/run.ts"
expect_typescript "ストアの窓からどこへでも送る" "送り先に '*' を使わない" "echo 'window.parent.postMessage(1, \"*\");' >> store-scripts/entry/run.ts"

clippy_rules() {
  local cases="$1" place="$work/clippy" out said name file message plant
  cp -R "$work/clean" "$place"
  perl -pi -e 's/"Window", /"Window", "XmlHttpRequest", /' "$place/crates/web/Cargo.toml"
  while IFS='|' read -r name file message plant; do
    printf '%s\n' "$plant" >> "$place/$file"
  done < "$cases"
  out=$(cd "$place" && CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$HOME/.hondana-target}-selftest" cargo clippy -q -p hondana-web --target wasm32-unknown-unknown -- -D warnings 2>&1 || true)
  said=$(awk '/^error/ { m = $0 } /^ *--> / { print m " @ " $2 }' <<<"$out")
  while IFS='|' read -r name file message plant; do
    if grep -F "$message" <<<"$said" | grep -qF "@ $file:"; then echo "ok   $name"; else echo "失敗 $name: $file で「$message」が出なかった"; fi
  done < "$cases"
  rm -rf "$place"
}
cat > "$work/clippy-cases" <<'CASES'
web に文言組み立て|crates/web/src/app.rs|disallowed macro `std::format`|pub fn planted_words(n: usize) -> String { format!("{n}") }
web の下の階層で文言組み立て|crates/web/src/app/cards.rs|disallowed macro `std::format`|pub fn planted_words(n: usize) -> String { format!("{n}") }
web に日本語の文言|crates/web/src/app/choices.rs|literal non-ASCII character|pub const PLANTED: &str = "本棚";
画面の部品の中の日本語|crates/web/src/app/settings.rs|literal non-ASCII character|pub fn planted_view() -> impl IntoView { view! { <p>"本棚"</p> } }
web で並べ替え|crates/web/src/app/hand.rs|disallowed method `slice::sort_by_key`|pub fn planted_sort(v: &mut [String]) { v.sort_by_key(String::len); }
web で文字を整える|crates/web/src/app/state.rs|disallowed method `hondana_domain::normalize_text`|pub fn planted_key() -> String { hondana_domain::normalize_text("a") }
web で端末の保存領域|crates/web/src/app/import_panel.rs|disallowed method `web_sys::Window::local_storage`|pub fn planted_keep(w: &web_sys::Window) -> bool { w.local_storage().is_ok() }
web で位置をキーに|crates/web/src/app/series.rs|disallowed method `std::iter::Iterator::enumerate`|pub fn planted_keys(v: &[u8]) -> usize { v.iter().enumerate().count() }
web からほかの窓へ送る|crates/web/src/desktop_bridge.rs|disallowed method `web_sys::Window::post_message`|pub fn planted_send(w: &web_sys::Window) { let _sent = w.post_message(&wasm_bindgen::JsValue::NULL, "*"); }
web から通信|crates/web/src/app/updates.rs|disallowed type `web_sys::XmlHttpRequest`|pub fn planted_call(r: &web_sys::XmlHttpRequest) -> u16 { r.status().unwrap_or(0) }
CASES
cat > "$work/compile-cases" <<'CASES'
web から application の中の部品|crates/web/src/app/cards.rs|module `shelf` is private|pub fn planted_inner() -> usize { std::mem::size_of_val(&hondana_application::shelf::read_store_list::<hondana_adapters::InMemoryRepository>) }
web から本棚の保存先|crates/web/src/app/state.rs|field `storage` of struct `hondana_application::Bookshelf` is private|pub fn planted_storage(b: &Bookshelf) -> usize { std::mem::size_of_val(&b.storage) }
web で端末の保存先を作る|crates/web/src/app/settings.rs|struct `BrowserRepository` is private|pub fn planted_device() -> usize { std::mem::size_of::<hondana_storage::BrowserRepository>() }
CASES
compile_one_by_one() {
  local line one="$work/compile-case"
  while IFS= read -r line; do
    printf '%s\n' "$line" > "$one"
    clippy_rules "$one"
  done < "$work/compile-cases"
}
{ clippy_rules "$work/clippy-cases"; compile_one_by_one; } > "$work/said/900" &

echo "いつも出ている文" > "$work/before/always.sh"
expect_from always.sh "いつも出ている文は証拠にならない" "いつも出ている文" "true"
wait
last=$(printf %03d "$count")
grep -q "^失敗.*何も変えなくても" "$work/said/$last" || { echo "失敗 自己テストが、初めから出ている文を見分けていません"; exit 1; }
rm "$work/said/$last"
clippy_count=$(cat "$work/clippy-cases" "$work/compile-cases" | wc -l)
[ "$(cat "$work"/said/* | wc -l)" -eq "$((count - 1 + clippy_count))" ] || { echo "失敗 終わらなかった自己テストがあります"; exit 1; }
cat "$work"/said/*
! grep -q "^失敗" "$work"/said/* || exit 1
echo "制約のチェックはすべて働いています（$((count - 1 + clippy_count)) 件）"
