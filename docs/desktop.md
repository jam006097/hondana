# デスクトップ版（Tauri）

方式は [ADR-0007](adr/0007-desktop-login-windows.md)（手元データを読む [ADR-0006](adr/0006-desktop-local-libraries.md) は置き換え済み）。Web版（ブックマークレット）はそのまま残す。Mac に Kindle や Kobo のアプリを入れる必要はない。

## 使い方
1. 「Kindleにログイン」を押すと、アプリ内に Kindle の本棚ページの窓が開く。その窓で Amazon に自分でログインする。
2. 窓に本棚が出たら、元の画面で「Kindleから読み込む」を押す。一覧が本棚に並ぶ。
3. 楽天Koboも同じ（「楽天Koboにログイン」→「楽天Koboから読み込む」）。
4. ログインの窓は記録を残さない（incognito）。アプリを閉じるとログインは消え、次回はまたログインする。

## 仕組み
- `open_store_window`: ストアごとの窓（`store-kindle` / `store-kobo`）を incognito で開く。開いていれば前に出す。
- `collect_from_store`: 窓が本棚のオリジン（`https://read.amazon.co.jp` / `https://books.rakuten.co.jp`）を表示している時だけ、固定の JS（`adapters::desktop::store_collector`）を実行し、0.5秒ごとに結果を取りに行く（最大5分）。ログインページでは何もしない。
- `open_store_page`: 本の「Kindleで開く」などを、公式ページか確かめてから既定のブラウザで開く。
- 3つのコマンドは `main` の窓だけが呼べる。ストアの窓にはどの権限もない。

## Mac で動かす（初回）
```sh
cd ~/work/hondana && git pull
rustup target add wasm32-unknown-unknown
cargo install --locked trunk tauri-cli
bash scripts/install-hooks.sh
bash scripts/verify.sh                    # 全部のテスト（Mac では起動確認は飛ばす）
cd crates/desktop && cargo tauri dev      # 起動
```

## Mac で確かめること（クラウドではできない）
人の手が要るのは 3 と 6 のログインだけ。
1. `cargo tauri dev` で画面が開く。
2. 「Kindleにログイン」で窓が開き、Amazon のログイン画面か本棚が出る。
3. その窓で Amazon にログインできる（WebKit の窓でログインを止められないか）。
4. 本棚が出た状態で「Kindleから読み込む」を押すと本が並ぶ。冊数が本棚とだいたい合う。
5. 本の「Kindleで開く」で既定のブラウザに商品ページが開く。
6〜8. 楽天Koboで 2〜4 と同じ。

## 配布について
- `cargo tauri build` でできる .dmg は Apple の署名・公証がないため、ほかの人のMacでは警告が出る。署名には Apple Developer Program（有料）が要る。配布するかどうか、署名するかどうかは Ki が決める。
