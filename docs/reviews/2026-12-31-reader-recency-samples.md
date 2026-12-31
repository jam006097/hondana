# レビュー: 読む窓・読んだ順・サンプル（2026-12-31、ADR-0020）

## 進め方
- 実装とは別のサブエージェント2つに、差分のレビューと、Ki の依頼の文との照合を頼んだ。どちらもリポジトリは読むだけ。
- 見つかった不具合は、落ちるテストを足してから直した。

## 見つかって直したこと
| 不具合 | 直し方 | 守るテスト |
|---|---|---|
| ストアが開いたことをまだ記録していないと、裏の確認で開いた本が先頭から落ちる | ストアの順番と本棚の順位を分け、開いた印を持つ | `recency.rs`、`acceptance.test.cjs` |
| 起動から3秒の準備が、もう本を表示している窓を隠す | 準備は今ある窓に触らない | `warming_up_never_touches_a_window_that_may_be_showing_a_book` |
| 「サンプルコード対応」「立ち読み厳禁」など買った本が隠れる | 印の中身が決まった言葉と日付だけの時に限る | `bought_books_that_only_mention_such_words_are_not_samples` |
| 括弧の無い印や著者名の無いサンプルが、買った本の横に出る | 見つけた印をそのまま外して比べる | `samples.rs` |
| 1つのストアの質問に答えないと、ほかのストアの順番が直らない | 順番は毎回すべてのストアで直す | `desktop.test.cjs` |
| 初めて読んだストアの本が、開いた本の前に出る | 開いた本の後ろに置く | `the_first_list_of_a_store_comes_behind_books_opened_here` |
| ストアを選んでも、表紙が別のストアの本を開く | 選んだストアの本を先にする | `choosing_a_store_puts_the_copy_of_that_store_first` |
| サンプルが抜けている巻を埋める、無くなった本と数える、出せない冊数を出す | 買った本だけで数える | `samples.rs` |
| 実物確認が、窓が出ただけで合格になる | 公式リーダーに着いてページが描かれた時だけ合格 | `the_live_check_passes_only_when_a_page_is_drawn_in_the_official_reader` |
| 確認の記録が残ったまま「すべて緑」と出る | 済んでいない時は別の文を出す。指紋の対象を広げる | `live-check-status.sh` |

## 直した後の再確認で見つかったこと
同じ確認係に直した差分を見せると、直したことで生まれた不具合が見つかった。決め方を単純にし、操作を無作為に組み合わせる6000通りのテストを足した。

| 不具合 | 直し方 | 守るテスト |
|---|---|---|
| 起動し直すたびに順番が崩れる | 保存した本棚は `Library::restore` でそのまま戻す | `restarting_changes_nothing_on_a_shelf_with_books_opened_in_several_stores` |
| 新しい本の質問に遅れて答えると、古い一覧で順番が戻る | 確かめるたびに質問の中身を新しい一覧に替える | `answering the question about new books late uses the latest list` |
| ストアが追いつくと、後で開いた別のストアの本が下がる | ほかで読んだ本は、ストアの順で前にある開いた本のすぐ後ろに置く | `whatever_is_opened_here_stays_in_order_even_when_the_stores_lag_behind` |
| 一覧から一度抜けた本が、戻った時に先頭へ飛ぶ | 抜けた本は比べる対象から外す | `a_book_missing_from_one_list_does_not_look_just_read_when_it_returns` |

## 実物確認
- `docs/live-check.txt` のとおり、Kindle・楽天Kobo・honto で本が開いた。Kindle のサンプルの印も実物で働いた。

## 最後の確認
- 前の版で保存した本棚は、更新後の最初の確認で順番の変化を見落としていた。前の順位をストアの順番として読む（`a_shelf_saved_before_store_places_were_kept_still_notices_books_read_elsewhere`）。
- 確認の途中で本棚を空にすると、消した本を「新しい本」と聞いていた。棚に無いストアの答えは捨てる（`a check that returns after the shelf was cleared asks nothing`）。

## 残ること
- 「今はしない」を押したストアが毎回先に聞かれ、ほかのストアの新しい本の知らせが後回しになる（読み込みボタンでは取り込める）。
- 実物確認は画面の押しボタンを通らない。押してからの流れは、ストアの返事をまねた `journey.test.cjs` で確かめている。
- honto は閲覧順を持たないので、ほかの端末で読んだ honto の本は前に出ない。
