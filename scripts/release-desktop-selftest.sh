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

[ "$failed" = 0 ] && echo "版作りの事前確認はすべて働いています"
exit "$failed"
