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
