#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$HOME/.hondana-target}"
key="${HONDANA_UPDATER_KEY:-$HOME/.tauri/hondana-updater.key}"
releases="${HONDANA_RELEASES:-$HOME/.hondana-releases/desktop}"
stop() { echo "$1"; exit 1; }

version=$(node -e 'console.log(require("./crates/desktop/tauri.conf.json").version)')
tag="v$version"
[ -z "$(git status --porcelain)" ] || stop "コミットしていない変更があります"
git rev-parse -q --verify "refs/tags/$tag" >/dev/null || stop "タグ $tag がありません。tauri.conf.json の version を上げてコミットし、git tag $tag してから実行してください"
[ "$(git rev-list -n 1 "$tag")" = "$(git rev-parse HEAD)" ] || stop "タグ $tag が今のコミットを指していません"
if [ -n "${HONDANA_RELEASE_DRY_RUN:-}" ]; then
  echo "$tag の版を作れます（確認だけ）"
  exit 0
fi

[ "$(uname -s)" = "Darwin" ] || stop "Mac で実行してください"
[ -f "$key" ] || stop "署名の鍵がありません。先に scripts/updater-keygen.sh"
[ -s crates/desktop/updater.pub ] || stop "公開鍵が入っていません。先に scripts/updater-keygen.sh を実行してコミット"
if [ -n "${APPLE_SIGNING_IDENTITY:-}" ]; then
  echo "Apple の署名をします: $APPLE_SIGNING_IDENTITY（公証は APPLE_API_KEY などが設定されている時だけ）"
else
  echo "Apple の署名なしで作ります（ほかの人の Mac では、初回に右クリック→開く が要ります）"
fi

bash scripts/proof-check.sh || stop "確かめていない機能は出しません"
bash scripts/live-check-status.sh --release || { echo "実物確認が終わるまで新しい版は作りません"; exit 1; }
bash scripts/verify.sh
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
pubkey=$(tr -d '\n' < crates/desktop/updater.pub)
export HONDANA_BUNDLE_CONFIG="{\"plugins\":{\"updater\":{\"pubkey\":\"$pubkey\"}}}"
TAURI_SIGNING_PRIVATE_KEY="$(cat "$key")" TAURI_SIGNING_PRIVATE_KEY_PASSWORD="" \
  bash -c 'cd crates/desktop && cargo tauri build --bundles app,dmg --config "$HONDANA_BUNDLE_CONFIG"'

bundle="$CARGO_TARGET_DIR/release/bundle"
archive=$(ls "$bundle"/macos/*.app.tar.gz)
dmg=$(ls "$bundle"/dmg/*.dmg)
opened=$(mktemp -d)
trap 'rm -rf "$opened"' EXIT
tar -xzf "$archive" -C "$opened"
codesign --verify --deep --strict "$opened"/*.app || stop "アプリの署名が正しくありません（ほかの Mac で「壊れている」と出ます）"
! grep -rqaF "$HOME" "$opened" || stop "アプリの中に、この Mac のユーザー名を含む場所が残っています"
unset RUSTFLAGS
pub_date=$(date -u +%Y-%m-%dT%H:%M:%SZ)
manifest=$(cargo run -q -p hondana-adapters --example write_update_manifest -- "$version" "$(uname -m)" "$archive.sig" "$pub_date")
file_name=$(sed -n 1p <<<"$manifest")
out="$releases/$version"
rm -rf "$out"
mkdir -p "$out"
cp "$archive" "$out/$file_name"
cp "$dmg" "$out/"
(cd "$out" && shasum -a 256 -- * > SHA256SUMS)
before="$opened/latest.json"
[ ! -f "$releases/latest.json" ] || cp "$releases/latest.json" "$before"
sed -n 2p <<<"$manifest" > "$releases/latest.json"
bash scripts/update-check.sh || { [ ! -f "$before" ] || cp "$before" "$releases/latest.json"; rm -rf "$out"; stop "更新を確かめられなかったので、この版は公開できません"; }
echo "版 $version を $out に用意しました（更新ファイル・dmg・SHA256SUMS）。公開は scripts/deploy-updates.sh。"
