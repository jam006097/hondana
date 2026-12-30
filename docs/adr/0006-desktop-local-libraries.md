# ADR-0006 デスクトップ版は、パソコンの公式アプリの手元データを読む

- 状態: 置き換え済み（2026-12-31、[ADR-0007](0007-desktop-login-windows.md)）。Ki が Mac にストアのアプリを入れたくないため
- 背景: Ki の判断で「ブラウザ＋ブックマークレット」は違和感があるため、デスクトップ版を別に作る。Web版（ADR-0003）は消さずに残す。方針（Rust、ビューアプリ、ログイン情報を扱わない、無料、人の手を減らす）は変えない。
- 決定:
  - Tauri 2 でデスクトップアプリにする。画面は Web版の Leptos 画面をそのまま使い、デスクトップで動いている時だけ「このパソコンのアプリから読み込む」ボタンを出す。domain / application / adapters は共有する。
  - 本棚の一覧は、利用者のパソコンにある公式アプリの手元データを**読み取り専用**で読む。通信もログインもしない。
    - Kindle（Mac）: `~/Library/Containers/com.amazon.Lassen/Data/Library/Protected/BookData.sqlite` の `ZBOOK`（`ZBOOKID` = `A:<ASIN>-…`、`ZDISPLAYTITLE`）。著者は `ZSYNCMETADATAATTRIBUTES` の plist から読む（キー名は未確認）。根拠: [Zenn: 新しいKindle for Macの蔵書一覧](https://zenn.dev/yamazaking/articles/kindle-manage)、[Zenn: Swiftで書籍情報を取得](https://zenn.dev/am10/articles/d69febbfa1a658)、[はてな: 蔵書一覧を取得する](https://dominion525.hatenablog.jp/entry/2025/10/07/131151)
    - 楽天Kobo（Kobo Desktop）: `Kobo.sqlite` の `content` テーブル（`ContentType = 6`、`Accessibility = 1`、`___UserID <> 'removed'`、`Title`、`Attribution`、`CrossRevisionId`）。根拠: [Qiita: 電子書籍購入一覧作成(kobo honto dmm)](https://qiita.com/kokomadeyonda/items/027ae8506bfaaeb6eec7)
  - 読んだ行は Web版と同じ `hondana-import` 形式に変換してから、同じ検証（`parse_import` と `Holding::new`）を通す。取り込み口を1つに保つため。
- 採らなかった案:
  - アプリ内のウェブ画面でストアにログインさせて一覧を読む: ストアのログイン画面を自分のアプリの窓に入れることになり、「ログイン情報に触れない」方針と利用者の安心を損なう。ストア側に止められる恐れもある。
  - デスクトップ版でもブックマークレットを使う: Ki が違和感を理由に退けた。
- 守り方: 手元データを読むクレート（`crates/local-sources`）は読み取り専用で開き、書き込みのSQL（INSERT / UPDATE / DELETE / DROP / ATTACH など）を書くと check-constraints が止める。デスクトップ側も通信のクレートは入れない。外部リンクは `Store::is_official_link` を通ったものだけ既定のブラウザで開く。
- リスク・未確認:
  - 公式アプリの手元データは非公開の形式で、アプリの更新で変わり得る。
  - Kindle の `ZBOOK` に最新の本が入らないことがあるとの報告がある。
  - macOS は他のアプリのデータを読む時に許可を求めることがある（実機確認が要る）。
  - Windows の新しい Kindle アプリの保存場所は未調査。Kobo Desktop の Windows の場所は上の Qiita 記事にある。
