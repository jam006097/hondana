# 品質ゲート: デスクトップ版をログイン窓の方式へ（2026-12-31）

対象: ADR-0007。`crates/adapters/src/desktop.rs`（作り直し）、`import.rs`（`parse_from_store`）、`presenter.rs`（`StoreWindow`）、`bookmarklet/desktop.js`、`crates/web`（デスクトップの操作）、`crates/desktop`（Tauri の殻）。`crates/local-sources` は削除。

## 1. テストの妥当性
- adapters のテスト（`tests/desktop_collect.rs`）と `bookmarklet/desktop.test.cjs` と `e2e/desktop.test.cjs` は、実装の前に書いて落ちることを確かめた。`store_collector` のテストだけは実装と同時に書いたため、赤を確かめていない（中身の確認は下の jsdom テストが兼ねる）。
- アプリがストアの窓で実行する JS そのものを `examples/write_collectors.rs` で書き出し、`e2e/collector.test.cjs` が jsdom のストアのページで実行する。Kindle・Kobo・ログインページの3通りと、ページに足す名前が2つだけであることを確かめる。
- 結果の読み取り `read_probe` は、Mac（WebKit）と Linux の `eval_with_callback` がどちらも「評価結果を JSON にした文字列」を渡す作り（wry 0.58 のソースで確認）に合わせ、空・`null`・壊れた値・実行中・項目の欠けをすべて「待つ」にするテストを置いた。
- cargo-mutants（desktop.rs / import.rs / presenter.rs、91件）: 見逃し3件。
  - `presenter::join_notices` の2件: 手元データの方式でしか使っていなかった関数が残っていた。削除した。
  - `import::to_percent` の `<`→`<=`: 既知の等価ミュータント（`docs/equivalent-mutants.txt`）。
  - `desktop.rs` は見逃しなし。

## 2. テストのリファクタリング
- e2e の偽の Tauri は、呼び出しを JSON にして記録する形にそろえ、窓をまたぐオブジェクトの比較の手間をなくした。

## 3. コードのリファクタリング
- `parse_message` は `parse_from_store` を使う形にし、「頼んだストアと一致するか」の判定を1か所にした。
- `desktop_bridge` は呼び出しを `call` にまとめ、アプリ側の断り（文字列）をそのまま画面に出す。

## 4. アーキテクチャのリファクタリング
- 窓のラベル・開始URL・実行する JS・結果の読み取りは adapters（受け渡しの形）に置き、Tauri の殻は窓の操作と待ち合わせだけにした。画面の文言は presenter の `StoreWindow`。
- 依存は desktop → adapters → domain のまま。SQLite の依存がなくなった。

## 5. レビュー
- ビューアプリの範囲: 読むのは Ki 自身の本棚ページの一覧だけ。Web版のブックマークレットと同じ取得（同じオリジンの一覧JSON）。
- 無料・サーバーなし: 変わらない。
- 規約の点は ADR-0007 に記録。Ki は聞いたうえで決めた。

## 6. セキュリティレビュー
- ログイン情報: アプリはパスワード欄に触れない。JS を動かすのは、Rust が窓のオリジンを確かめた本棚のページ（`read.amazon.co.jp` / `books.rakuten.co.jp`）だけで、ログインページでは動かない。窓は incognito で、アプリを閉じるとログインは残らない（検出: `.incognito(true)` がなければ止める）。
- ストアの窓の権限: コマンドは `AppManifest` で宣言し、`main` の窓にだけ許した。ストアのページからはアプリのどのコマンドも呼べない（検出: capability の `remote`、ストアの窓や `*` への許可、AppManifest なし）。
- 受け取る値: ストアのページの他のスクリプトは結果を書き換えられる。だから結果は信用せず、画面で `parse_from_store`（頼んだストアか）→ `parse_import` → `Holding::new`（公式のリンク・表紙だけ）を通す。Web版の postMessage と同じ扱い。
- 外部リンク: これまで通り `official_store_link` を通ったものだけを既定のブラウザで開く。
- 検討して見送ったこと: ストアの窓の移動先を https だけに絞る案。ログインの途中で about:blank などの枠を使うサイトがあり、Ki のログインを壊す恐れがあるため、Mac で確かめるまで入れない。
- `cargo audit`: 脆弱性 0。保守終了の警告4件（paste、zbus 系）は経過観察。
- テストの書名は架空のもの。Ki の本棚のデータはリポジトリに入れていない。

## 7. 仕上げ
- `bash scripts/verify.sh`: すべて緑（Rust・ブックマークレット19件・画面テスト25件・起動確認）。
