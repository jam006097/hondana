# 品質ゲート: デスクトップ版の自動更新（2026-12-31）

対象: ADR-0009 の追記。`adapters::desktop::update`、`presenter::UpdateNotice`、`web`（更新の案内）、`desktop`（updater の組み込みと2つのコマンド）、`scripts/updater-keygen.sh`・`release-desktop.sh`・`deploy.sh`、`scripts/check-constraints-selftest.sh`。

## 1. テストの妥当性
- adapters（8件）と画面（6件）は実装の前に書いて落ちることを確かめた。`crates/desktop/tests/updater_config.rs`（5件）は設定を書いた後に足したので、赤は確かめていない（設定の値を1つずつ変えれば落ちる内容）。
- cargo-mutants（update.rs、23件）: 見逃しなし。
- 使い捨ての鍵（一時フォルダ、すぐ削除）で `updater-keygen.sh` を動かし、鍵の権限が 600 になること、公開鍵の形がテストの想定どおりであること、`cargo tauri signer sign` で署名でき、その署名から `latest.json` を作れることを確かめた。秘密鍵の形も check-constraints の検出パターンと一致した。

## 2〜4. リファクタリング・アーキテクチャ
- 判断（公開鍵の有無、版とプロセッサの形、更新一覧の形、文言）は adapters に置き、Tauri の殻は updater を呼ぶだけ。
- 画面の Tauri 呼び出しを、引数あり・なしの2つにまとめた（`settle`）。

## 5. レビュー
- 通信はアプリの更新確認の1か所だけで、行き先は自分の Cloudflare Pages。本の一覧やログイン情報は送らない。
- 公開鍵が入るまでは確認しないので、鍵を作る前のアプリも今まで通り動く（起動確認済み）。

## 6. セキュリティレビュー
- 更新ファイルは署名つきで、アプリは埋め込んだ公開鍵で確かめてから入れる。`requireSignedVersion` で古い版に戻す攻撃を防ぐ。`dangerous...`・`allowDowngrades` は使わない（検出）。
- 秘密鍵は Ki の Mac の `~/.tauri` だけ（権限 600）。中身・`.key` ファイル・環境変数への直書きをリポジトリに入れたら検出する。
- 画面には updater の権限を渡さず、Rust のコマンドを `main` の窓だけに許す。
- 制約チェックの自己テストを作ったところ、以前の書き換えで2つのチェック（プラグインの禁止、公式ページの確認）が消えていたこと、整形で1つのチェックが働かなくなっていたことが分かった。復元・修正し、自己テストを verify.sh に入れた。
- `cargo audit`: 脆弱性 0（updater で依存が増えたが、保守終了の警告は前と同じ4件）。

## 7. 仕上げ
- `bash scripts/verify.sh`: すべて緑（制約の自己テスト16件、ブックマークレット19件、画面テスト54件、起動確認、cargo-audit）。

## Ki に頼むこと（公開の前に確認）
- Mac で `scripts/updater-keygen.sh`（Mac の Claude Code でもできる）。できた公開鍵をコミット。
- 最初の更新ファイルを Cloudflare Pages に置く前の確認（アドレスを知っていれば誰でもアプリを取得できるようになるため）。
