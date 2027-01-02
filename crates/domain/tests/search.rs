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
