# 失敗と再発防止の記録

| 日付 | 起きたこと | 防いだ仕組み |
| --- | --- | --- |
| 2026-12-30 | 共有フォルダ上でテストバイナリが実行できなかった | verify.sh / build.sh が `CARGO_TARGET_DIR` を `$HOME/.hondana-target` に固定 |
| 2026-12-30 | `missing_errors_doc` がコメント禁止と衝突 | workspace.lints で許可。エラー型そのものを説明にする |
| 2026-12-30 | テスト補助関数の `unwrap` が clippy で落ちた | テストファイル先頭の `#![allow(clippy::unwrap_used)]` だけ許可。製品コードの allow は check-constraints が検出 |
| 2026-12-30 | 空のストアが残ると、同じ本棚でも等しくならなかった | `Library::replace_store` が空なら消す。往復テストで固定 |
| 2026-12-30 | コメント検出が文字列中の `)//` を誤検出 | 検出パターンを行頭か `; { } ,` の後の空白付き `//` に限定 |
| 2026-12-30 | web に文言組み立てが残っていた | web 内の `format!`・並べ替え・正規化を check-constraints が検出 |
| 2026-12-30 | ブックマークレットのオリジン埋め込みが Rust の Debug 書式だった（JSと規則が違う） | presenter::bookmarklet_program で JSON 文字列＋U+2028/2029 エスケープ。テストで固定 |
| 2026-12-30 | 共有フォルダ上で Trunk が出力先を作り直せなかった | build.sh の出力先を `$HOME/.hondana-dist` に固定 |
| 2026-12-30 | 同じ本にKoboを足してもカードが描き直されず、Koboのリンクが出なかった（一覧のキーが位置と書名だった） | カードのモデル全体をキーにする。web での `enumerate()` を check-constraints が検出。e2e で固定 |
| 2026-12-30 | 整形後のコードに対する文字列置換が黙って空振りした（AI側の作業ミス） | 先に失敗するテストを書く手順（TDD）で検出。編集後は必ず verify.sh |
| 2026-12-30 | 自作の受け入れ判定（リンク・表紙のホスト）が adapters の2か所に分かれていた | domain の `Store` と `Holding::new` に集約。公式以外のリンクでは Holding を作れない |
| 2026-12-30 | cargo-mutants を共有のビルド先で並列実行し、検出済みの変更を「見逃し」と誤報告 | `scripts/mutants.sh` は CARGO_TARGET_DIR を外して実行 |
| 2026-12-30 | 同じクレートを自分自身の dev-dependency にする方式で、ミュータントテストの結果が不安定 | テスト用ビルダーを `crates/testkit` に分離。testkit を通常の依存に入れたら check-constraints が検出 |
| 2026-12-30 | ミューテーションテストで、URLの危険文字・エラーメッセージ・保存形式のストア名がテストされていないと分かった | テストを追加。`scripts/mutants.sh` が生き残りを検出したら失敗 |
| 2026-12-31 | verify が赤のままコミットしてプッシュした（コマンドを `;` でつないでいた） | `scripts/install-hooks.sh` の pre-commit フックで、fmt・制約・clippy・テストが通らないとコミットできない |
| 2026-12-31 | 手元データの写しで WAL を写す処理がテストされていなかった（ミューテーションテストで発見） | WAL にだけある本を読むテストを追加 |
| 2026-12-31 | rusqlite 0.37 が同梱する SQLite に脆弱性（RUSTSEC-2026-0459） | rusqlite 0.44 に上げて解消。quality-gate で毎回 `cargo audit` |
| 2026-12-31 | 別の窓から作った Promise を Tauri の返事として受け取れなかった（e2e で発見） | `Promise::resolve` で包んで、どこで作られた Promise でも受け取る |
| 2026-12-31 | デスクトップ版が Mac に両ストアのアプリを入れる前提で、Ki の使い方に合わなかった（方式の見込み違い） | ADR-0007 でログイン窓の方式へ。手元データの依存（rusqlite など）を入れたら check-constraints が検出 |
| 2026-12-31 | ストアの窓からアプリを呼べる設定にすると、ストアのページの他のスクリプトからも呼べてしまう（設計時に検討） | capability の `remote`・ストアの窓への許可・AppManifest なしを check-constraints が検出。結果はアプリから取りに行く |
| 2026-12-31 | ログイン窓に記録が残ると、ログイン情報をアプリの領域に残すことになる（設計時に検討） | `WebviewWindowBuilder` に `.incognito(true)` がなければ check-constraints が検出 |
