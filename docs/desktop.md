# デスクトップ版（Tauri）

方式は [ADR-0007](adr/0007-desktop-login-windows.md) と [ADR-0008](adr/0008-desktop-keep-login-and-shelf.md)（手元データを読む [ADR-0006](adr/0006-desktop-local-libraries.md) は置き換え済み）。Web版は 2026-12-31 にやめ、このデスクトップ版だけにした（[ADR-0018](adr/0018-desktop-only.md)）。Mac に Kindle や Kobo のアプリを入れる必要はない。

## 使い方
1. 「Kindleから読み込む」を押す。初めてのときは Kindle の本棚ページの窓が開き、ログインを頼まれるので、その窓で Amazon に自分でログインする（「ログインしたままにする」を選ぶと切れにくい）。
2. もう一度「Kindleから読み込む」を押すと、一覧が本棚に並ぶ。
3. 楽天Koboも同じ。
4. ログイン状態は普通のブラウザと同じくこのパソコンに残るので、次からは「読み込む」だけ。読み込んだ本棚もパソコンに保存され、起動するとすぐ出る（「このパソコンに保存する」をオフにすると消える）。
5. ログイン状態を消したいときは、ストアの窓（「ログイン」ボタンで開く）でログアウトする。

## 仕組み
- `open_store_window`: ストアごとの窓（`store-kindle` / `store-kobo`）を開く。開いていれば前に出す。ログイン状態は WebView 自身がこのパソコンに残す。
- `collect_from_store`: 窓がなければ開き、ページが本棚のオリジンで読み込み終わるまで待つ（ログインページが5秒続いたら窓を前に出してログインを頼む）。その後、窓が本棚のオリジン（`https://read.amazon.co.jp` / `https://books.rakuten.co.jp`）を表示している時だけ、固定の JS（`adapters::desktop::store_collector`）を実行し、0.5秒ごとに結果を取りに行く（最大5分）。ログインページでは何もしない。
- `open_store_page`: 本の「Kindleで開く」などを、公式の読む場所（ADR-0011）か確かめてから既定のブラウザで開く。
- 3つのコマンドは `main` の窓だけが呼べる。ストアの窓にはどの権限もない。

## Mac で動かす（初回）
```sh
cd ~/work/hondana && git pull
rustup target add wasm32-unknown-unknown
cargo install --locked trunk tauri-cli
bash scripts/install-hooks.sh
bash scripts/verify.sh                    # 全部のテスト（Docker の中で動く。docs/docker.md）
cd crates/desktop && cargo tauri dev      # 起動
```

## 自動更新（ADR-0009）
- 初回だけ: `bash scripts/updater-keygen.sh` で署名の鍵を作る（秘密鍵は `~/.tauri/hondana-updater.key`、このMacの外に出さない）。できた `crates/desktop/updater.pub` をコミットする。
- 新しい版を出す: `tauri.conf.json` の version を上げてコミット → `git tag v<版>` → `bash scripts/release-desktop.sh`（更新ファイル・dmg・SHA256SUMS ができる）→ Ki の確認を取って `bash scripts/deploy-updates.sh`。Apple の署名をする時は、先に `APPLE_SIGNING_IDENTITY` などを設定する（ADR-0019）。
- 署名の鍵がないと `cargo tauri build` は止まる（更新ファイルの署名が要る設定のため）。版を作る時は `release-desktop.sh` を使う。
- 入っているアプリは、起動時に新しい版を見つけると「更新して再起動」を出す。設定の「最新バージョンを確認」か、メニューの「Help」からも確かめられる。

## Mac で確かめること（クラウドではできない）
人の手が要るのは 3 と 7 のログインだけ。
1. `cargo tauri dev` で画面が開く。
2. 「Kindleから読み込む」で窓が開き、ログインを頼む案内が出る。
3. その窓で Amazon にログインできる（WebKit の窓でログインを止められないか）。
4. もう一度「Kindleから読み込む」で本が並ぶ。冊数が本棚とだいたい合う。
5. アプリを閉じて開き直すと、本棚がすぐ出る。「Kindleから読み込む」がログインなしで通る。
6. 本の「Kindleで開く」で既定のブラウザに Kindle のリーダーが開く（漫画と文字の本の両方）。
7〜9. 楽天Koboで 2〜5 と同じ。

## 配布について
- 更新ファイルは Cloudflare Pages（プロジェクト `hondana`）に置く。アドレスを知っていれば誰でも取得できるので、最初の公開の前に Ki に確認する。
- `cargo tauri build` でできる .dmg は Apple の署名・公証がないため、ほかの人のMacでは警告が出る。署名には Apple Developer Program（有料）が要る。配布するかどうか、署名するかどうかは Ki が決める。

## Windows（ADR-0019）
- 設定は `tauri.windows.conf.json`（NSIS のインストーラー）。GitHub の Actions で `windows-build` を手動で動かすと、Windows でテストとインストーラーのビルドを確かめられる（配布はしない）。
- Windows 版の配布と自動更新は未決。
