#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
git ls-files -co --exclude-standard -z | tar --null -T - -cf - | tar -xf - -C "$work"
cd "$work"
git init -q && git add -A && git -c user.name=t -c user.email=t@example.invalid commit -qm base
version=$(node -e 'console.log(require("./crates/desktop/tauri.conf.json").version)')
failed=0

expect() {
  local name="$1" expected="$2"
  local out
  out=$(HONDANA_RELEASE_DRY_RUN=1 bash scripts/release-desktop.sh 2>&1 || true)
  if grep -qF "$expected" <<<"$out"; then
    echo "ok   $name"
  else
    echo "失敗 $name: 「$expected」が出なかった: $out"
    failed=1
  fi
}

expect "タグがない" "タグ v$version がありません"
git tag "v$version"
expect "タグが今のコミット" "v$version の版を作れます"
echo x > extra.txt && git add extra.txt && git -c user.name=t -c user.email=t@example.invalid commit -qm extra
expect "タグが古いコミット" "タグ v$version が今のコミットを指していません"
echo y >> extra.txt
expect "コミットしていない変更" "コミットしていない変更があります"

export HONDANA_RELEASES="$work/releases/desktop"
mkdir -p "$HONDANA_RELEASES/9.9.9"
echo '{"version":"9.9.9"}' > "$HONDANA_RELEASES/latest.json"
echo app > "$HONDANA_RELEASES/9.9.9/x.app.tar.gz"
proven() {
  local name="$1" wanted="$2" got=0
  bash scripts/proven.sh > /dev/null || got=1
  [ "$got" -eq "$wanted" ] && echo "ok   $name" || { echo "失敗 $name"; failed=1; }
}
proven "更新を確かめていない版は公開しない" 1
bash scripts/proven.sh --record
proven "更新を確かめた版は公開できる" 0
echo other > "$HONDANA_RELEASES/9.9.9/x.app.tar.gz"
proven "確かめた後に入れ替えたアプリは公開しない" 1
bash scripts/proven.sh --record
echo '{"version":"9.9.9","url":"other"}' > "$HONDANA_RELEASES/latest.json"
proven "確かめた後に変えた案内は公開しない" 1

[ "$failed" = 0 ] && echo "版作りの事前確認はすべて働いています"
exit "$failed"
