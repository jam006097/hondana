#![allow(clippy::unwrap_used)]

use hondana_domain::{
    Holding, Library, Percent, SortKey, Store, ViewQuery, normalize_text,
};
use hondana_testkit::{kindle, kobo};

fn holding(store: Store, id: &str, title: &str, authors: &[&str]) -> Holding {
    let builder = match store {
        Store::Kindle => kindle(id, title),
        Store::Kobo => kobo(id, title),
        Store::Honto => hondana_testkit::honto(id, title),
    };
    builder.authors(authors).build().unwrap()
}

#[test]
fn normalize_converts_fullwidth_removes_spaces_and_lowercases() {
    assert_eq!(
        normalize_text("ＳＴＡＲ×ＨＡＲＢＯＲ （１）"),
        "star×harbor(1)"
    );
    assert_eq!(
        normalize_text("Plain  Garden\u{3000}達人"),
        "plaingarden達人"
    );
}

#[test]
fn wave_marks_and_dashes_are_compared_as_one_kind() {
    assert_eq!(
        normalize_text("架空〜医師〜"),
        normalize_text("架空～医師～")
    );
    assert_eq!(normalize_text("投資――真理"), normalize_text("投資ーー真理"));
}

#[test]
fn books_without_authors_are_matched_by_title() {
    let mut library = Library::default();
    library.replace_store(
        Store::Kindle,
        vec![holding(Store::Kindle, "B1", "無名の本", &[])],
    );
    library.replace_store(
        Store::Kobo,
        vec![holding(Store::Kobo, "k1", "無名の本", &[])],
    );
    assert_eq!(library.view(&ViewQuery::default()).len(), 1);
}

#[test]
fn same_book_in_both_stores_is_one_entry_with_two_holdings() {
    let mut library = Library::default();
    library.replace_store(
        Store::Kindle,
        vec![holding(
            Store::Kindle,
            "B1",
            "テストの架空読本",
            &["Kai Bell"],
        )],
    );
    library.replace_store(
        Store::Kobo,
        vec![holding(
            Store::Kobo,
            "k1",
            "テストの架空読本",
            &["Ｋａｉ Ｂｅｌｌ"],
        )],
    );
    let shelf = library.view(&ViewQuery::default());
    assert_eq!(shelf.len(), 1);
    assert_eq!(shelf[0].stores(), vec![Store::Kindle, Store::Kobo]);
}

#[test]
fn different_books_are_separate_entries() {
    let mut library = Library::default();
    library.replace_store(
        Store::Kindle,
        vec![
            holding(Store::Kindle, "B1", "リフォームの架空読本", &["Mia Ford"]),
            holding(Store::Kindle, "B2", "Plain Garden", &["Rin Mori"]),
        ],
    );
    assert_eq!(library.view(&ViewQuery::default()).len(), 2);
}

#[test]
fn reimporting_a_store_replaces_only_that_store() {
    let mut library = Library::default();
    library.replace_store(
        Store::Kindle,
        vec![holding(Store::Kindle, "B1", "古い本", &[])],
    );
    library.replace_store(
        Store::Kobo,
        vec![holding(Store::Kobo, "k1", "楽天の本", &[])],
    );
    library.replace_store(
        Store::Kindle,
        vec![holding(Store::Kindle, "B2", "新しい本", &[])],
    );
    let titles: Vec<String> = library
        .view(&ViewQuery::default())
        .iter()
        .map(|e| e.title().as_str().to_owned())
        .collect();
    assert_eq!(titles, vec!["新しい本", "楽天の本"]);
}

#[test]
fn replace_store_ignores_holdings_of_other_stores() {
    let mut library = Library::default();
    library.replace_store(
        Store::Kindle,
        vec![holding(Store::Kobo, "k1", "紛れ込んだ本", &[])],
    );
    assert_eq!(library.view(&ViewQuery::default()).len(), 0);
}

#[test]
fn sorts_by_author_then_title() {
    let mut library = Library::default();
    library.replace_store(
        Store::Kindle,
        vec![
            holding(Store::Kindle, "B1", "b", &["佐藤"]),
            holding(Store::Kindle, "B2", "a", &["佐藤"]),
            holding(Store::Kindle, "B3", "c", &["伊藤"]),
        ],
    );
    let query = ViewQuery {
        sort: SortKey::Author,
        ..ViewQuery::default()
    };
    let titles: Vec<String> = library
        .view(&query)
        .iter()
        .map(|e| e.title().as_str().to_owned())
        .collect();
    assert_eq!(titles, vec!["c", "a", "b"]);
}

#[test]
fn filters_by_store() {
    let mut library = Library::default();
    library.replace_store(
        Store::Kindle,
        vec![holding(Store::Kindle, "B1", "キンドルの本", &[])],
    );
    library.replace_store(
        Store::Kobo,
        vec![holding(Store::Kobo, "k1", "コボの本", &[])],
    );
    let query = ViewQuery {
        store: Some(Store::Kobo),
        ..ViewQuery::default()
    };
    let shelf = library.view(&query);
    assert_eq!(shelf.len(), 1);
    assert_eq!(shelf[0].title().as_str(), "コボの本");
}

#[test]
fn searches_title_or_author_after_normalizing() {
    let mut library = Library::default();
    library.replace_store(
        Store::Kindle,
        vec![
            holding(Store::Kindle, "B1", "ＴＤＤ入門", &["和田"]),
            holding(Store::Kindle, "B2", "料理の本", &["和田"]),
            holding(Store::Kindle, "B3", "別の本", &["山田"]),
        ],
    );
    let by_title = ViewQuery {
        search: "tdd".to_owned(),
        ..ViewQuery::default()
    };
    assert_eq!(library.view(&by_title).len(), 1);
    let by_author = ViewQuery {
        search: "和 田".to_owned(),
        ..ViewQuery::default()
    };
    assert_eq!(library.view(&by_author).len(), 2);
}

#[test]
fn entry_keeps_reading_progress_and_open_links_per_store() {
    let mut library = Library::default();
    library.replace_store(
        Store::Kindle,
        vec![kindle("B1", "本").percent(42).build().unwrap()],
    );
    let shelf = library.view(&ViewQuery::default());
    let held = shelf[0].holdings();
    assert_eq!(held.len(), 1);
    assert_eq!(held[0].percent_read().map(Percent::value), Some(42));
    assert_eq!(
        held[0].open_url().as_str(),
        "https://read.amazon.co.jp/?asin=B1"
    );
}

#[test]
fn library_counts_holdings_per_store() {
    let mut library = Library::default();
    library.replace_store(
        Store::Kindle,
        vec![
            holding(Store::Kindle, "B1", "a", &[]),
            holding(Store::Kindle, "B2", "b", &[]),
        ],
    );
    assert_eq!(library.count(Store::Kindle), 2);
    assert_eq!(library.count(Store::Kobo), 0);
}

#[test]
fn volumes_sort_by_number_not_by_letters() {
    let mut library = Library::default();
    library.replace_store(
        Store::Kindle,
        vec![
            holding(Store::Kindle, "B1", "架空の冒険 10", &[]),
            holding(Store::Kindle, "B2", "架空の冒険 2", &[]),
            holding(Store::Kindle, "B3", "架空の冒険 1", &[]),
        ],
    );
    let titles: Vec<String> = library
        .view(&ViewQuery::default())
        .iter()
        .map(|e| e.title().as_str().to_owned())
        .collect();
    assert_eq!(
        titles,
        vec!["架空の冒険 1", "架空の冒険 2", "架空の冒険 10"]
    );
}

#[test]
fn a_new_reading_of_a_store_counts_books_added_and_gone_by_their_store_id() {
    use hondana_domain::StoreChange;
    let mut library = Library::default();
    library.replace_store(
        Store::Kindle,
        vec![
            kindle("A", "一巻").build().unwrap(),
            kindle("B", "二巻").build().unwrap(),
        ],
    );
    let fresh = vec![
        kindle("B", "二巻").build().unwrap(),
        kindle("C", "三巻").build().unwrap(),
        kindle("D", "四巻").build().unwrap(),
    ];
    assert_eq!(
        library.change_for(Store::Kindle, &fresh),
        StoreChange { added: 2, gone: 1 }
    );
    assert_eq!(
        library.change_for(Store::Kobo, &fresh),
        StoreChange { added: 0, gone: 0 }
    );
}

fn recent_titles(books: Vec<hondana_testkit::HoldingBuilder>) -> Vec<String> {
    let query = ViewQuery {
        sort: SortKey::Recent,
        ..ViewQuery::default()
    };
    hondana_testkit::shelf(books)
        .unwrap()
        .view(&query)
        .iter()
        .map(|entry| entry.title().as_str().to_owned())
        .collect()
}

#[test]
fn recently_opened_books_come_first_and_the_rest_follow_by_title() {
    let books = vec![
        kindle("K2", "前に読んだ本").recent(1),
        kindle("K1", "きのう読んだ本").recent(0),
        kindle("K9", "あ・古い保存"),
        kobo("R1", "楽天で最近の本").recent(0),
    ];
    assert_eq!(
        recent_titles(books),
        [
            "きのう読んだ本",
            "楽天で最近の本",
            "前に読んだ本",
            "あ・古い保存"
        ]
    );
}

#[test]
fn the_shelf_starts_with_recently_opened_books() {
    assert_eq!(SortKey::default(), SortKey::Recent);
}

#[test]
fn a_book_in_both_stores_takes_its_most_recent_place() {
    let books = vec![
        kindle("K1", "他の本").recent(0),
        kindle("K2", "両方の本").recent(5),
        kobo("R0", "楽天の本").recent(1),
        kobo("R1", "両方の本").recent(0),
    ];
    assert_eq!(recent_titles(books), ["両方の本", "他の本", "楽天の本"]);
}

#[test]
fn only_newly_bought_books_count_as_news() {
    use hondana_domain::StoreChange;
    assert!(StoreChange { added: 1, gone: 0 }.has_new_books());
    assert!(StoreChange { added: 2, gone: 3 }.has_new_books());
    assert!(!StoreChange { added: 0, gone: 3 }.has_new_books());
    assert!(!StoreChange::default().has_new_books());
}

#[test]
fn the_library_names_the_stores_it_has_books_from() {
    let mut library = Library::default();
    assert_eq!(library.stores(), Vec::new());
    library.replace_store(
        Store::Kobo,
        vec![kobo("a", "架空の本").build().unwrap()],
    );
    assert_eq!(library.stores(), [Store::Kobo]);
}
