#![allow(clippy::unwrap_used)]

use hondana_domain::{
    Author, Holding, HttpsUrl, Library, Percent, SortKey, Store, StoreItemId, Title, ViewQuery, dedupe_key,
    normalize_text,
};

fn holding(store: Store, id: &str, title: &str, authors: &[&str]) -> Holding {
    Holding {
        store,
        item_id: StoreItemId::parse(id).unwrap(),
        title: Title::parse(title).unwrap(),
        authors: authors.iter().map(|a| Author::parse(a).unwrap()).collect(),
        cover_url: None,
        percent_read: None,
        open_url: HttpsUrl::parse("https://example.com/item").unwrap(),
    }
}

#[test]
fn normalize_converts_fullwidth_removes_spaces_and_lowercases() {
    assert_eq!(normalize_text("ＳＰＹ×ＦＡＭＩＬＹ （１）"), "spy×family(1)");
    assert_eq!(
        normalize_text("Clean  Architecture\u{3000}達人"),
        "cleanarchitecture達人"
    );
}

#[test]
fn dedupe_key_uses_normalized_title_and_first_author() {
    let a = holding(
        Store::Kindle,
        "B1",
        "ＳＰＹ×ＦＡＭＩＬＹ （１）",
        &["遠藤 達哉", "別の人"],
    );
    let b = holding(Store::Kobo, "k1", "SPY×FAMILY(1)", &["遠藤達哉"]);
    assert_eq!(dedupe_key(&a), dedupe_key(&b));
}

#[test]
fn dedupe_key_without_author_uses_title_only() {
    let a = holding(Store::Kindle, "B1", "無名の本", &[]);
    let b = holding(Store::Kobo, "k1", "無名の本", &[]);
    assert_eq!(dedupe_key(&a), dedupe_key(&b));
}

#[test]
fn same_book_in_both_stores_is_one_entry_with_two_holdings() {
    let mut library = Library::default();
    library.replace_store(
        Store::Kindle,
        vec![holding(Store::Kindle, "B1", "テスト駆動開発", &["Kent Beck"])],
    );
    library.replace_store(
        Store::Kobo,
        vec![holding(Store::Kobo, "k1", "テスト駆動開発", &["Ｋｅｎｔ Ｂｅｃｋ"])],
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
            holding(Store::Kindle, "B1", "リファクタリング", &["Martin Fowler"]),
            holding(Store::Kindle, "B2", "Clean Architecture", &["Robert C. Martin"]),
        ],
    );
    assert_eq!(library.view(&ViewQuery::default()).len(), 2);
}

#[test]
fn reimporting_a_store_replaces_only_that_store() {
    let mut library = Library::default();
    library.replace_store(Store::Kindle, vec![holding(Store::Kindle, "B1", "古い本", &[])]);
    library.replace_store(Store::Kobo, vec![holding(Store::Kobo, "k1", "楽天の本", &[])]);
    library.replace_store(Store::Kindle, vec![holding(Store::Kindle, "B2", "新しい本", &[])]);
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
    library.replace_store(Store::Kindle, vec![holding(Store::Kobo, "k1", "紛れ込んだ本", &[])]);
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
    library.replace_store(Store::Kindle, vec![holding(Store::Kindle, "B1", "キンドルの本", &[])]);
    library.replace_store(Store::Kobo, vec![holding(Store::Kobo, "k1", "コボの本", &[])]);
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
    let mut kindle = holding(Store::Kindle, "B1", "本", &[]);
    kindle.percent_read = Some(Percent::new(42).unwrap());
    library.replace_store(Store::Kindle, vec![kindle]);
    let shelf = library.view(&ViewQuery::default());
    let held = shelf[0].holdings();
    assert_eq!(held.len(), 1);
    assert_eq!(held[0].percent_read.map(Percent::value), Some(42));
    assert_eq!(held[0].open_url.as_str(), "https://example.com/item");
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
