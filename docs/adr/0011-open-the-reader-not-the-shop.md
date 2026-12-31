# ADR-0011 本のボタンは購入ページではなく、読む場所を開く

- 状態: 採用（2026-12-31）
- 背景: 「Kindleで開く」が商品ページ（`www.amazon.co.jp/dp/…`）を開いていた。Ki の指摘「もう持っているのだから買うわけがない。電子書籍のリーダーを開くべき」。
- 決定:
  - Kindle: 本棚の一覧データにある公式のリーダーの URL（`webReaderUrl`）を開く。漫画は `/kindle-library/manga-wr/<ASIN>`、文字の本は `/?asin=<ASIN>`。URL がない・公式でない・別の本を指す時は `https://read.amazon.co.jp/?asin=<ASIN>` にする。
  - 楽天Kobo（デスクトップ版）: 対象の本のリーダーを、アプリの窓 `store-kobo-reader` で直接開く。Kobo には本ごとの固定の URL がなく、ライブラリのページが押すたびに `web-api/webreaderAuthLink` へ `productId` を送って一時リンクを受け取る（公開スクリプト `my-library.js` と、Ki のログイン済みの画面で確認）。同じことを `bookmarklet/kobo-reader.js` がライブラリのページの中で行い、そのページ自身がリーダーへ移る。
  - 一時リンクはログインの代わりになるので、アプリ（Rust・画面）には渡さず、ログにも残さない（ADR-0002）。移る先は https の `*.kobo.com` だけ。
  - 小説などブラウザで読めない本は、楽天がリンクを返さない。その時は「楽天Koboのアプリで読んでください」と出す。
  - 楽天Kobo（Web版）: 他サイトのページの中で動けないので、ライブラリを開く。
  - Kindle は既定のブラウザで開く。
  - 前の版が保存した商品ページのリンクは、読み込む時に読む場所へ置き換える（本棚を読み込み直さなくてよい）。
- 守り方: domain の `Store::is_official_link` が認めるのは Kindle のリーダーのホストと Kobo のライブラリだけ。商品ページへのリンクを持つ `Holding` は型として作れず、デスクトップ版の `open_store_page` も開かない。
- リスク: `webReaderUrl` は公開された仕様ではない。なくなっても ASIN からの URL で開く。`webreaderAuthLink` も公開された仕様ではなく、変わったら本ごとに開けなくなる（ライブラリの窓は残る）。
