#![allow(clippy::unwrap_used)]

use hondana_domain::{Library, ViewQuery};
use hondana_testkit::{HoldingBuilder, kindle, shelf};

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

#[test]
fn half_width_katakana_finds_full_width_titles() {
    let books = vec![
        kindle("B3", "タビの話").authors(&["佐藤"]),
        kindle("B4", "ほしぞら日記").authors(&["スズキ"]),
    ];
    assert_eq!(found(books.clone(), "ｽｽﾞｷ"), ["ほしぞら日記"]);
    assert_eq!(found(books, "ﾀﾋﾞ"), ["タビの話"]);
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
