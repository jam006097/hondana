#![allow(clippy::unwrap_used)]

use hondana_domain::{Grouping, Library, ShelfGroup, SortKey, Store, ViewQuery, group_entries};
use hondana_testkit::{kindle, kobo};

fn library(books: &[(&str, &[&str])]) -> Library {
    let mut library = Library::default();
    let holdings = books
        .iter()
        .enumerate()
        .map(|(index, (title, authors))| kindle(&format!("B{index}"), title).authors(authors).build().unwrap())
        .collect();
    library.replace_store(Store::Kindle, holdings);
    library
}

fn grouped(library: &Library, query: &ViewQuery, grouping: Grouping) -> Vec<(String, Vec<String>)> {
    group_entries(library.view(query), grouping)
        .into_iter()
        .map(|group| match group {
            ShelfGroup::Single(entry) => (String::from("-"), vec![entry.title().as_str().to_owned()]),
            ShelfGroup::Series(bundle) | ShelfGroup::Author(bundle) => (
                bundle.name().to_owned(),
                bundle.entries().iter().map(|e| e.title().as_str().to_owned()).collect(),
            ),
        })
        .collect()
}

fn row(name: &str, titles: &[&str]) -> (String, Vec<String>) {
    (name.to_owned(), titles.iter().map(|t| (*t).to_owned()).collect())
}

#[test]
fn series_is_the_default_grouping() {
    assert_eq!(Grouping::default(), Grouping::Series);
}

#[test]
fn volumes_of_one_series_become_one_bundle_in_volume_order() {
    let shelf = library(&[
        ("架空の冒険（１０） (架空コミックス)", &["山田"]),
        ("架空の冒険（２） (架空コミックス)", &["山田"]),
        ("別の本", &["佐藤"]),
    ]);
    assert_eq!(
        grouped(&shelf, &ViewQuery::default(), Grouping::Series),
        vec![
            row("-", &["別の本"]),
            row(
                "架空の冒険",
                &[
                    "架空の冒険（２） (架空コミックス)",
                    "架空の冒険（１０） (架空コミックス)"
                ]
            ),
        ]
    );
}

#[test]
fn a_single_volume_stays_a_plain_book() {
    let shelf = library(&[("架空の冒険 1", &["山田"])]);
    assert_eq!(
        grouped(&shelf, &ViewQuery::default(), Grouping::Series),
        vec![row("-", &["架空の冒険 1"])]
    );
}

#[test]
fn volumes_from_both_stores_share_a_bundle() {
    let mut shelf = library(&[("架空の冒険 1", &["山田 太郎"])]);
    shelf.replace_store(
        Store::Kobo,
        vec![kobo("k2", "架空の冒険（２）").authors(&["山田太郎"]).build().unwrap()],
    );
    assert_eq!(
        grouped(&shelf, &ViewQuery::default(), Grouping::Series),
        vec![row("架空の冒険", &["架空の冒険 1", "架空の冒険（２）"])]
    );
}

#[test]
fn same_name_by_unrelated_authors_is_not_one_series() {
    let shelf = library(&[("入門 1", &["山田"]), ("入門 2", &["佐藤"])]);
    assert_eq!(
        grouped(&shelf, &ViewQuery::default(), Grouping::Series),
        vec![row("-", &["入門 1"]), row("-", &["入門 2"])]
    );
}

#[test]
fn one_shared_author_or_a_missing_author_is_enough_for_a_series() {
    let shelf = library(&[
        ("架空の冒険 1", &["原作者", "作画"]),
        ("架空の冒険 2", &["作画", "原作者"]),
        ("架空の冒険 3", &[]),
    ]);
    assert_eq!(grouped(&shelf, &ViewQuery::default(), Grouping::Series).len(), 1);
    let unknown_first = library(&[("架空の冒険 1", &[]), ("架空の冒険 2", &["山田"])]);
    assert_eq!(
        grouped(&unknown_first, &ViewQuery::default(), Grouping::Series).len(),
        1
    );
}

#[test]
fn books_can_be_grouped_by_first_author() {
    let shelf = library(&[
        ("い", &["山田 太郎", "別の人"]),
        ("架空の冒険 10", &["山田太郎"]),
        ("架空の冒険 2", &["山田太郎"]),
        ("ろ", &["佐藤"]),
    ]);
    let query = ViewQuery {
        sort: SortKey::Author,
        ..ViewQuery::default()
    };
    assert_eq!(
        grouped(&shelf, &query, Grouping::Author),
        vec![
            row("-", &["ろ"]),
            row("山田 太郎", &["い", "架空の冒険 2", "架空の冒険 10"]),
        ]
    );
}

#[test]
fn books_without_an_author_are_not_grouped_together() {
    let shelf = library(&[("い", &[]), ("ろ", &[])]);
    assert_eq!(
        grouped(&shelf, &ViewQuery::default(), Grouping::Author),
        vec![row("-", &["い"]), row("-", &["ろ"])]
    );
}

#[test]
fn grouping_can_be_turned_off() {
    let shelf = library(&[("架空の冒険 1", &["山田"]), ("架空の冒険 2", &["山田"])]);
    assert_eq!(
        grouped(&shelf, &ViewQuery::default(), Grouping::Separate),
        vec![row("-", &["架空の冒険 1"]), row("-", &["架空の冒険 2"])]
    );
}

#[test]
fn kanji_and_arabic_volumes_line_up_in_one_series() {
    let shelf = library(&[
        ("第三集: 『夜の話 他』 架空の生活 (Japanese Edition)", &["山田"]),
        ("第一集: 「朝の話 他」 架空の生活 (Japanese Edition)", &["山田"]),
        ("架空の生活 十", &["山田"]),
        ("第2集: 「昼の話 他」 架空の生活 (Japanese Edition)", &["山田"]),
    ]);
    assert_eq!(
        grouped(&shelf, &ViewQuery::default(), Grouping::Series),
        vec![row(
            "架空の生活",
            &[
                "第一集: 「朝の話 他」 架空の生活 (Japanese Edition)",
                "第2集: 「昼の話 他」 架空の生活 (Japanese Edition)",
                "第三集: 『夜の話 他』 架空の生活 (Japanese Edition)",
                "架空の生活 十",
            ]
        )]
    );
}
