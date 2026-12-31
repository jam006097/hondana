#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
git ls-files -co --exclude-standard -z | tar --null -T - -cf - | tar -xf - -C "$work"
ln -s "$PWD/node_modules" "$work/node_modules"
(cd "$work" && git init -q && git add -A >/dev/null)
failed=0

expect() { expect_from check-constraints.sh "$@"; }
expect_limit() { expect_from limits.sh "$@"; }
expect_typescript() { expect_from typescript.sh "$@"; }

expect_from() {
  local script="$1" name="$2" expected="$3" plant="$4"
  rm -rf "$work.case" && cp -r "$work" "$work.case"
  (cd "$work.case" && eval "$plant" && git add -A >/dev/null)
  local out
  out=$(cd "$work.case" && bash "scripts/$script" 2>&1 || true)
  if grep -qF "$expected" <<<"$out"; then
    echo "ok   $name"
  else
    echo "失敗 $name: 「$expected」が出なかった"
    failed=1
  fi
  rm -rf "$work.case"
}

expect "コメント" "コメントは禁止" "echo '// note' >> crates/domain/src/text.rs"
expect "lintを黙らせる" "lint を黙らせない" "echo '#[allow(dead_code)] fn f() {}' >> crates/domain/src/text.rs"
expect "通信のクレート" "通信・解析のクレート" "echo 'reqwest = \"0.12\"' >> crates/adapters/Cargo.toml"
expect "パスワードの語" "パスワードや認証情報" "echo 'fn password() {}' >> crates/adapters/src/import.rs"
expect "web に文言組み立て" "web はUIの結線だけ" "echo 'fn f() -> String { format!(\"x\") }' >> crates/web/src/app.rs"
expect "web の下の階層で文言組み立て" "web はUIの結線だけ" "echo 'fn f() -> String { format!(\"x\") }' >> crates/web/src/app/cards.rs"
expect "web に日本語の文言" "画面の文言は adapters::presenter に置く" "echo 'const T: &str = \"本棚\";' >> crates/web/src/app.rs"
expect "深い階層の通信" "アプリから通信しない" "mkdir -p crates/adapters/src/desktop/deep && echo 'fn f() { fetch(); }' > crates/adapters/src/desktop/deep/x.rs"
expect "シェルのプラグイン" "Tauri プラグインを入れない" "echo 'tauri-plugin-shell = \"2\"' >> crates/desktop/Cargo.toml"
expect "公式ページの確認なし" "official_store_link で公式ページか確かめる" "perl -pi -e 's/official_store_link/any_link/g' crates/desktop/src/main.rs"
expect "外部ページの権限" "ストアのページ（外部のサイト）から" "perl -pi -e 's/\"identifier\"/\"remote\": {\"urls\": [\"https:\\/\\/x\"]}, \"identifier\"/' crates/desktop/capabilities/default.json"
expect "ストアの窓に権限" "ストアのログイン窓に権限を与えない" "node -e 'const f=\"crates/desktop/capabilities/default.json\";const fs=require(\"fs\");const c=JSON.parse(fs.readFileSync(f));c.windows.push(\"store-kindle\");fs.writeFileSync(f,JSON.stringify(c,null,2))'"
expect "main 以外の窓に権限" "main の窓だけ" "node -e 'const f=\"crates/desktop/capabilities/default.json\";const fs=require(\"fs\");const c=JSON.parse(fs.readFileSync(f));c.windows.push(\"reader\");fs.writeFileSync(f,JSON.stringify(c,null,2))'"
expect "AppManifest なし" "AppManifest で宣言し" "perl -pi -e 's/AppManifest/Manifest/g' crates/desktop/build.rs"
expect "常駐スクリプト" "常駐のスクリプトを入れない" "echo 'fn f() { initialization_script(); }' >> crates/desktop/src/main.rs"
expect "ワークフローの時間上限" "timeout-minutes を付ける" "perl -ni -e 'print unless /timeout-minutes/' .github/workflows/security-audit.yml"
expect "ワークフローの秘密情報" "秘密情報を使わない" "echo '      - run: echo \${{ secrets.X }}' >> .github/workflows/security-audit.yml"
expect "秘密鍵" "秘密鍵をリポジトリに置かない" "echo 'dW50cnVzdGVkIGNvbW1lbnQ6IHJzaWduIGVuY3J5cHRlZCBzZWNyZXQga2V5' > crates/desktop/updater.pub"
expect "更新の安全確認を外す" "更新の安全確認を外さない" "perl -pi -e 's/\"requireSignedVersion\"/\"dangerousAcceptInvalidCerts\": true, \"requireSignedVersion\"/' crates/desktop/tauri.conf.json"
expect "DBの依存" "公式アプリの手元データは読まない" "echo 'rusqlite = \"0.44\"' >> crates/adapters/Cargo.toml"

expect "要件が指すテスト" "docs/domain の要件が指すテストが無い" "perl -pi -e 's/fn a_single_volume_stays_a_plain_book/fn renamed/' crates/domain/tests/grouping.rs"
expect "配布版に実物確認" "実物確認のしくみは開発用ビルドだけ" "perl -ni -e 'print unless /^\\#\\[cfg\\(debug_assertions/' crates/desktop/src/main.rs"
expect "配布版にログインなしの切り替え" "ログインなしで始める切り替えは開発用ビルドだけ" "perl -pi -e 's/cfg!\\(debug_assertions\\) && //' crates/desktop/src/main.rs"
expect "実物確認なしの版作り" "実物確認が済むまで新しい版を作らない" "perl -ni -e 'print unless /live-check-status/' scripts/release-desktop.sh"
expect "版作りのスクリプトの場所" "beforeBuildCommand は crates/ から見た場所" "perl -pi -e 's#bash ../scripts/#bash ../../scripts/#' crates/desktop/tauri.conf.json"
expect "版作りの公開鍵" "版作りに公開鍵" "perl -ni -e 'print unless /HONDANA_BUNDLE_CONFIG=/' scripts/release-desktop.sh"
expect "Linux専用の書き方" "Mac でも動く書き方にする" "echo 'cp --parents a b' >> scripts/e2e.sh"

expect "手書きのJavaScript" "JavaScript は書かない" "echo 'x()' > e2e/x.cjs"
expect "TypeScriptのコメント" "コメントは禁止" "echo '// note' >> bookmarklet/entry/run.ts"
expect "ストアの窓のCookie" "パスワードや認証情報" "echo 'cookie' >> bookmarklet/honto-shelf.ts"
expect "ストアの窓の外部通信" "外部のコードを読み込まず" "echo 'fetch(\"https://x.example\")' >> bookmarklet/entry/run.ts"
expect_limit "長い行" "1行は80桁まで" "echo 'const WIDE_LINE_WIDE_LINE_WIDE_LINE: [&str; 3] = [\"aaaaaaaaaa\", \"bbbbbbbbbbbb\", \"c\"];' >> crates/domain/src/text.rs"
expect_limit "複雑な関数" "複雑さ（循環的複雑度）は7まで" "echo 'fn f(n: u8) -> u8 { match n { 1 => 1, 2 => 2, 3 => 3, 4 => 4, 5 => 5, 6 => 6, 7 => 7, 8 => 8, _ => 0 } }' >> crates/domain/src/text.rs"
expect_limit "24行をゆるめる" "24行まで" "perl -pi -e 's/= 24/= 240/' clippy.toml"
long_function=$(printf 'export function long(n: number) {\\n'; printf '  console.log(n);\\n%.0s' $(seq 23); printf '}\\n')
branchy='export const pick = (n: number) => n === 1 ? 1 : n === 2 ? 2 : n === 3 ? 3 : n === 4 ? 4 : n === 5 ? 5 : n === 6 ? 6 : n === 7 ? 7 : 8;'
expect_typescript "長い関数" "max-lines-per-function" "printf '$long_function' > e2e/x.ts"
expect_typescript "TypeScriptの複雑な関数" "complexity" "echo '$branchy' > e2e/x.ts"
expect_typescript "型の間違い" "error TS" "echo 'export const n: number = \"x\";' > e2e/x.ts"
expect_typescript "作り直していないJS" "元の TypeScript と違います" "echo 'x()' >> bookmarklet/built/look.js"
expect_limit "TypeScriptの上限をゆるめる" "複雑さは7まで" "perl -pi -e 's/MOST_BRANCHES = 7/MOST_BRANCHES = 9/' eslint.config.ts"
expect_limit "複雑さをゆるめる" "複雑さは7まで" "perl -pi -e 's/^most_branches=7/most_branches=70/' scripts/limits.sh"
expect_limit "測る道具が落ちる" "複雑さを測れませんでした" "perl -pi -e 's/\\(lizard/(false/' scripts/limits.sh"
expect_limit "部品ごとの設定" "部品ごとに置かない" "echo 'max_width = 200' > crates/rustfmt.toml"
expect_limit "lint をまとめて外す" "行数の上限を外さない" "echo '#![allow(clippy::pedantic)]' >> crates/domain/tests/grouping.rs"
expect_limit "カバレッジをゆるめる" "カバレッジは90%以上" "perl -pi -e 's/least=90/least=50/' scripts/coverage.sh"
expect_limit "テストで行数の上限を外す" "行数の上限を外さない" "echo '#![allow(clippy::too_many_lines)]' >> crates/domain/tests/grouping.rs"
expect_limit "測る道具が無い" "複雑さを測れませんでした" "perl -pi -e 's/\\(lizard/(no-such-lizard/' scripts/limits.sh"
expect "ストアの窓の外部通信（バッククォート）" "外部のコードを読み込まず" "echo 'fetch(\`https://x.example\`)' >> bookmarklet/entry/run.ts"
expect_typescript "ゆるい比べ方" "deepEqual で比べる" "echo 'import a from \"node:assert/strict\"; a.partialDeepStrictEqual([], []);' > e2e/x.ts"
expect_typescript "ゆるい比べ方の取り込み" "deepEqual で比べる" "echo 'import { partialDeepStrictEqual } from \"node:assert/strict\"; partialDeepStrictEqual([], []);' > e2e/x.ts"
expect_limit "80桁をゆるめる" "max_width は 80" "perl -pi -e 's/= 80/= 800/' rustfmt.toml"

[ "$failed" -eq 0 ] && echo "制約のチェックはすべて働いています"
exit "$failed"
