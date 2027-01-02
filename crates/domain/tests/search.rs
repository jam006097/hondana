#![allow(clippy::unwrap_used)]

use hondana_domain::{Library, ViewQuery};
use hondana_testkit::{HoldingBuilder, kindle, kobo, shelf};

fn found(books: Vec<HoldingBuilder>, search: &str) -> Vec<String> {
    let library: Library = shelf(books).unwrap();
    let query = ViewQuery {
        search: search.to_owned(),
        ..ViewQuery::default()
    };
    let mut titles: Vec<String> = library
        .view(&query)
        .iter()
        .map(|entry| entry.title().as_str().to_owned())
        .collect();
    titles.sort();
    titles
}

fn books() -> Vec<HoldingBuilder> {
    vec![
        kindle("B1", "架空の旅 1").authors(&["山田 太郎"]),
        kindle("B2", "架空の海").authors(&["山田 太郎"]),
        kindle("B3", "タビの話").authors(&["佐藤"]),
        kindle("B4", "ほしぞら日記").authors(&["スズキ"]),
    ]
}

#[test]
fn words_split_by_spaces_may_match_the_author_and_the_title() {
    assert_eq!(found(books(), "山田 旅"), ["架空の旅 1"]);
    assert_eq!(found(books(), "旅　山田"), ["架空の旅 1"]);
}

#[test]
fn every_word_has_to_be_found() {
    assert_eq!(found(books(), "山田 星"), Vec::<String>::new());
    assert_eq!(found(books(), "山田"), ["架空の旅 1", "架空の海"]);
}

#[test]
fn hiragana_and_katakana_find_each_other() {
    assert_eq!(found(books(), "たび"), ["タビの話"]);
    assert_eq!(found(books(), "ホシゾラ"), ["ほしぞら日記"]);
    assert_eq!(found(books(), "すずき"), ["ほしぞら日記"]);
}

#[test]
fn a_search_of_only_spaces_shows_every_book() {
    assert_eq!(found(books(), " \u{3000} ").len(), 4);
}

#[test]
fn books_whose_titles_differ_only_in_kana_stay_apart() {
    let two = vec![kindle("B1", "タビ"), kobo("k1", "たび")];
    assert_eq!(found(two, ""), ["たび", "タビ"]);
}

#[test]
fn half_width_katakana_finds_full_width_titles() {
    assert_eq!(found(books(), "ｽｽﾞｷ"), ["ほしぞら日記"]);
    assert_eq!(found(books(), "ﾀﾋﾞ"), ["タビの話"]);
}

#[test]
fn upper_and_lower_case_letters_find_each_other() {
    let latin = vec![kindle("B9", "Kasora Notes").authors(&["Ann"])];
    assert_eq!(found(latin.clone(), "kasora"), ["Kasora Notes"]);
    assert_eq!(found(latin, "ＫＡＳＯＲＡ"), ["Kasora Notes"]);
}

#[test]
fn a_word_with_a_long_vowel_mark_matches_in_either_kana() {
    let marked = vec![kindle("B8", "ラーメン日記").authors(&["佐藤"])];
    assert_eq!(found(marked, "らーめん"), ["ラーメン日記"]);
}

#[test]
fn half_width_sound_marks_join_the_kana_before_them() {
    let marked = vec![
        kindle("B7", "パンの本").authors(&["ヴァン"]),
        kindle("B6", "ガイド").authors(&["佐藤"]),
    ];
    assert_eq!(found(marked.clone(), "ﾊﾟﾝ"), ["パンの本"]);
    assert_eq!(found(marked.clone(), "ｳﾞｧﾝ"), ["パンの本"]);
    assert_eq!(found(marked.clone(), "ｶﾞｲﾄﾞ"), ["ガイド"]);
    assert_eq!(found(marked, "ﾞｶ"), Vec::<String>::new());
}
