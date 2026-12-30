# デスクトップ版（Tauri）

方式は [ADR-0006](adr/0006-desktop-local-libraries.md)。Web版（ブックマークレット）はそのまま残す。

## 仕組み
- 画面は Web版と同じ Leptos の画面。Tauri の中で動いている時だけ「このパソコンのアプリから読み込む」ボタンが出て、ブックマークレットの案内は消える。
- ボタンを押すと Rust 側の `read_local_libraries` が、Kindle アプリと Kobo Desktop の本棚データを**一時フォルダに写してから**読み、`hondana-import` 形式で画面に返す。元のファイルには触れない。
- 本の「Kindleで開く」などは `open_store_page` が公式ページか確かめてから、既定のブラウザで開く。

## Mac でビルドして動かす（初回）
```sh
cd ~/work/hondana && git pull
rustup target add wasm32-unknown-unknown
cargo install --locked trunk tauri-cli
bash scripts/install-hooks.sh
cd crates/desktop && cargo tauri dev      # 開発用に起動
cd crates/desktop && cargo tauri build    # .app と .dmg を作る（署名なし）
```

## Mac で確かめること（クラウドではできない）
1. 起動して、ボタンでKindleとKoboの本が並ぶか。
2. 初回に macOS が「ほかのアプリのデータへのアクセス」を求めるか。求められたら許可して読めるか。
3. Kindle の本の数が、Kindle アプリの本棚とだいたい合うか（`ZBOOK` に最新の本が入らないという報告がある）。
4. Kindle の著者名が出るか（plist のキー名は推測で、出なければ空欄になる）。
5. 「Kindleで開く」「楽天Koboで開く」で既定のブラウザに商品ページが開くか。
6. Kobo Desktop の本棚データの場所が `~/Library/Application Support/Kobo/Kobo Desktop Edition/Kobo.sqlite` で合っているか。

## 配布について
- `cargo tauri build` でできる .dmg は Apple の署名・公証がないため、ほかの人のMacでは警告が出る。署名には Apple Developer Program（有料）が要る。配布するかどうか、署名するかどうかは Ki が決める。
- Windows は Kobo Desktop の場所（`%LOCALAPPDATA%\Kobo\Kobo Desktop Edition\Kobo.sqlite`）は分かっているが、新しい Kindle アプリの保存場所は未調査なので、今は Mac だけを対象にしている。
