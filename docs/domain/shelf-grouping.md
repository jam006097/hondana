# 本棚のまとめ方（ドメインの要件）

このアプリの一番の価値は、Kindle と楽天Kobo に分かれた本を**1つの本棚として**見せること。
どの本とどの本を1つにするかの決まりを、ここに言葉で書く。コードの型名とテスト名はこの言葉に合わせる。

## 言葉（ユビキタス言語）

| 言葉 | 意味 | 型 |
|---|---|---|
| 所有 | あるストアで買った1冊 | `Holding`（値） |
| 書名 | ストアが付けた名前そのもの。飾りや巻も混ざっている | `Title`（値） |
| 飾り | 作品の名前ではない部分。レーベル名・「(Japanese Edition)」・無料版の印 | `decoration` |
| 数 | 算用数字・漢数字・記号（Ⅱ・②）で書かれた番号 | `numeral` |
| サンプル | 試し読み・期間限定無料の本。初めは隠す | `Edition::Sample` |
| 巻 | シリーズの中の順番。上・中・下や 10.5 も巻 | `Volume`（値） |
| 話 | 1話ずつ売られる本の順番。巻とは別のもの | `Volume`（並び順だけに使う） |
| シリーズ名 | 書名から飾りと巻を除いた名前 | `SeriesTitle`（値） |
| 本の名前 | 店が違っても同じ本なら等しくなる名前 | `BookName`（値） |
| 本 | 同じ本の所有を集めたもの。本棚に並ぶ1冊 | `ShelfEntry` |
| 本棚 | 全ストアの所有。本の重なりを1つにする責任を持つ | `Library`（集約） |
| まとまり | 一緒に見せる本の集まり（シリーズか作者） | `Bundle`、`group_entries`（ドメインサービス） |

「同じ本か」と「同じシリーズか」は別の問い。同じ本の判定は、間違えると持っている本が1冊隠れるので**厳しく**する。
シリーズの判定は、間違えても本は隠れないので**ゆるく**する。

## 要件

テストの場所: S = `crates/domain/tests/series.rs`、N = `crates/domain/tests/numerals.rs`、G = `crates/domain/tests/grouping.rs`、P = `crates/domain/tests/samples.rs`、R = `crates/domain/tests/recency.rs`、B = `crates/adapters/tests/both_stores.rs`

### 数の読み方
| 番号 | 決まり | テスト |
|---|---|---|
| N1 | 漢数字は 0〜999 を読む（十二、二十、百五） | N `every_kanji_number_is_read_as_a_volume` |
| N2 | 桁を並べた漢数字（二三、一〇）は、「第」や「巻」が付く時だけ読む。人の名前（一二三）を巻にしない | N `digits_side_by_side_need_a_volume_word` |
| N3 | 大字（壱・弐・参）と、Ⅱ・② の記号も数として読む | N `old_kanji_and_number_signs_are_read` |

### 巻の見つけ方
| 番号 | 決まり | テスト |
|---|---|---|
| V1 | 書名の終わりの「3」「（3）」「第3巻」「3巻」「第三集」「巻の一」「其の二」は巻 | S `volume_words_are_understood`、N `kanji_volumes_are_written_in_many_ways` |
| V2 | 巻の後ろに副題があってもよい | S `a_subtitle_after_the_volume_is_ignored`、N `a_subtitle_may_follow_a_kanji_volume` |
| V3 | 巻が書名の先頭にある時は、後ろの名前がシリーズ名（「第一集: 『副題』 シリーズ名」） | N `a_volume_at_the_start_is_followed_by_the_series` |
| V4 | 作品の名前の中の数は巻ではない（七つの、三千円、第一次） | N `kanji_numbers_inside_a_name_stay_in_the_name` |
| V5 | 何冊かを合わせた本（1〜3巻、全三巻）は、1つの巻ではない | S `numbers_that_are_not_volumes_stay_in_the_name`、N `sets_of_volumes_are_not_one_volume` |
| V6 | 話は、並び順には使うが巻とは別 | S `episodes_sold_one_by_one_are_one_series`、B `different_books_never_become_one` |

### 同じ本（厳しく）
| 番号 | 決まり | テスト |
|---|---|---|
| B1 | レーベル名と巻の書き方だけが違う本は同じ本。漢数字と算用数字の違いも含む | B `the_same_volume_bought_in_both_stores_is_one_book` |
| B2 | 著者が1人でも重なること（両方とも著者なしなら書名だけ） | B `the_same_book_is_found_when_the_stores_list_authors_in_another_order` |
| B3 | 版・年・分冊版・副題・話が違えば別の本 | B `different_books_never_become_one` |
| B4 | 同じストアの2冊は、書名が完全に同じ時だけ1冊 | B `two_editions_in_one_store_stay_two_books` |
| B5 | サンプルは、同じ本を買っていれば出さない。書名の無料版の印は除いて比べる | P `a_sample_never_appears_when_the_same_book_was_bought`、P `a_book_bought_in_one_store_hides_the_sample_of_another` |

### 同じシリーズ（ゆるく）
| 番号 | 決まり | テスト |
|---|---|---|
| G1 | シリーズ名が同じで、著者が1人でも重なる（著者が分からない本は入れる） | G `one_shared_author_or_a_missing_author_is_enough_for_a_series` |
| G2 | 巻の書き方が混ざっていてもよい。並びは数の順 | G `kanji_and_arabic_volumes_line_up_in_one_series` |
| G3 | 無料版は（表示した時）元のシリーズに入れる | B `trial_copies_join_the_series_they_belong_to` |
| G4 | カラー版・分冊版・第5部のように中身の分け方が違うものは、別のシリーズ | B `split_editions_are_a_series_of_their_own` |
| G5 | 1冊だけならまとめない | G `a_single_volume_stays_a_plain_book` |

### 最近読んだ順
| 番号 | 決まり | テスト |
|---|---|---|
| R1 | アプリで開いた本が、ストアに関係なく先頭 | R `a_book_opened_in_the_app_comes_first_whatever_its_store` |
| R2 | ストアの順で前に出てきた本は、先頭に移す。順が同じなら動かさない | R `books_read_on_another_device_move_ahead_in_the_order_the_store_gives`、R `reading_a_store_again_in_the_same_order_keeps_the_book_just_opened_first` |
| R3 | 順番だけを直す読み直し（`refresh_known`）は、本を足したり減らしたりしない。画面からは呼ばれていない（ADR-0021） | R `a_quiet_reading_updates_the_order_without_adding_or_removing_books` |

## やらないこと
- 英字のローマ数字（II、IV）。書名の英単語と区別できない。
- 名前の終わりにくっついた算用数字（架空13）。作品の名前と区別できない。コミックスと分かる時だけ読む。
- 書名が全く違う続編を1つにすること。書名だけでは分からない。
