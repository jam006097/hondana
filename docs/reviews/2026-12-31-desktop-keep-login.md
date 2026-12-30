# 品質ゲート: ログイン状態と本棚をパソコンに残す（2026-12-31）

対象: ADR-0008。`adapters::storage`（`persists_by_choice`・`opt_out_marker`）、`adapters::desktop`（`read_page_state`・`PAGE_STATE_SCRIPT`）、`presenter`（`persist_label`・`login_needed_notice`）、`web::device_storage`、`desktop/src/main.rs`（incognito をやめ、「読み込む」で窓を開いて待つ）。

## 1. テストの妥当性
- 保存の初期値・ページの状態・画面の保存（2件）は、実装の前に書いて落ちることを確かめた。
- cargo-mutants（desktop.rs / storage.rs / presenter.rs、75件）: 見逃し2件。どちらも `login_needed_notice` の文言で、テストを足したつもりの一括置換が空振りしていた。テストを入れ、tdd-cycle スキルに「赤を出力で目で見る」を足した（failure-guards に記録）。

## 2〜4. リファクタリング
- 「保存オン」の印 `"1"` が web と adapters の2か所にあったので adapters の `PERSIST_ON` にまとめた。
- 窓を開く処理を `store_window` にまとめ、「ログイン」と「読み込む」の両方で使う。
- ページへの問い合わせを `ask_page` にまとめ、状態確認と結果の取得で使う。
- 判定（保存の初期値・ページの状態）は adapters に置き、Tauri の殻は待ち合わせだけ。

## 5. レビュー
- Ki の決定どおり、パスワードは保存しない。外へは何も送らない。Web版の保存は初期値オフのまま。

## 6. セキュリティレビュー
- ログイン状態は WebView（WebKit）自身の保存領域にあり、アプリのコードは Cookie を読まない・書かない（「cookie」の語を検出）。
- ストアの窓に常駐のスクリプトを入れない（`initialization_script` などを検出）。JS は「読み込む」の時、ページが本棚のオリジンで読み込み終わってからだけ動く。ログインページでは何も動かない。オリジンはページ自身の `location.origin`（書き換えられない）と、Rust 側の窓のURLの両方で確かめる。
- ストアの窓には今まで通りコマンドの権限がない。
- 残るリスク: このパソコンを使える人はログイン済みの窓を開ける（普通のブラウザと同じ）。ADR-0008 に記録し、ログアウトの方法を docs/desktop.md に書いた。
- `cargo audit`: 脆弱性 0。保守終了の警告4件は経過観察。

## 7. 仕上げ
- `bash scripts/verify.sh`: すべて緑（ブックマークレット19件・画面テスト27件・起動確認）。
