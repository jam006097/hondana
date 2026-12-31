#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
git ls-files -co --exclude-standard -z | tar --null -T - -cf - | tar -xf - -C "$work"
(cd "$work" && git init -q && git add -A >/dev/null)
failed=0

expect() {
  local name="$1" expected="$2" plant="$3"
  rm -rf "$work.case" && cp -r "$work" "$work.case"
  (cd "$work.case" && eval "$plant" && git add -A >/dev/null)
  local out
  out=$(cd "$work.case" && bash scripts/check-constraints.sh 2>&1 || true)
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
expect "実物確認なしの版作り" "実物確認が済むまで新しい版を作らない" "perl -ni -e 'print unless /live-check-status/' scripts/release-desktop.sh"
expect "版作りのスクリプトの場所" "beforeBuildCommand は crates/ から見た場所" "perl -pi -e 's#bash ../scripts/#bash ../../scripts/#' crates/desktop/tauri.conf.json"
expect "版作りの公開鍵" "版作りに公開鍵" "perl -ni -e 'print unless /HONDANA_BUNDLE_CONFIG=/' scripts/release-desktop.sh"
expect "Linux専用の書き方" "Mac でも動く書き方にする" "echo 'cp --parents a b' >> scripts/e2e.sh"

[ "$failed" -eq 0 ] && echo "制約のチェックはすべて働いています"
exit "$failed"
