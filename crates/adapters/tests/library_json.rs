#![allow(clippy::unwrap_used)]

use hondana_adapters::{
    InMemoryRepository, library_from_json, library_to_json,
};
use hondana_application::Bookshelf;
use hondana_domain::{Library, Store, ViewQuery};
use hondana_testkit::{kindle, kobo};

fn sample() -> Library {
    let mut library = Library::default();
    let book = kindle("B07ABCDEF1", "架空の本")
        .authors(&["山田 太郎"])
        .cover("https://m.media-amazon.com/x.jpg")
        .percent(10)
        .build()
        .unwrap();
    library.replace_store(Store::Kindle, vec![book]);
    library
}

#[test]
fn library_survives_json_round_trip() {
    let library = sample();
    assert_eq!(
        library_from_json(&library_to_json(&library)).unwrap(),
        library
    );
}

#[test]
fn tampered_json_is_rejected_by_domain_rules() {
    let json = library_to_json(&sample())
        .replace("https://read.amazon.co.jp", "javascript:alert(1)//");
    assert!(library_from_json(&json).is_err());
}

#[test]
fn in_memory_repository_round_trips() {
    let mut shelf = Bookshelf::new(InMemoryRepository::default());
    shelf
        .read_store_list(
            Store::Kindle,
            sample().holdings(Store::Kindle).to_vec(),
        )
        .unwrap();
    assert_eq!(shelf.view_shelf(&ViewQuery::default()).unwrap().len(), 1);
}

#[test]
fn saved_links_must_still_point_to_the_store() {
    let json = library_to_json(&sample())
        .replace("https://read.amazon.co.jp/", "https://evil.example/");
    assert!(library_from_json(&json).is_err());
}

#[test]
fn saved_covers_from_unknown_hosts_are_rejected() {
    let json = library_to_json(&sample())
        .replace("https://m.media-amazon.com/", "https://evil.example/");
    assert!(library_from_json(&json).is_err());
}

#[test]
fn saved_format_names_stores_with_stable_codes() {
    let json = library_to_json(&sample());
    assert!(json.contains(r#""version":1"#));
    assert!(json.contains(r#""store":"kindle""#));
}

#[test]
fn storage_errors_explain_themselves() {
    assert_eq!(
        library_from_json("{").unwrap_err().to_string(),
        "保存データが壊れています"
    );
    assert_eq!(
        library_from_json(r#"{"version":9,"holdings":[]}"#)
            .unwrap_err()
            .to_string(),
        "保存データの版が違います"
    );
    let unknown = library_to_json(&sample())
        .replace(r#""store":"kindle""#, r#""store":"other""#);
    assert_eq!(
        library_from_json(&unknown).unwrap_err().to_string(),
        "保存データに知らないストアがあります"
    );
    let foreign = library_to_json(&sample())
        .replace("https://read.amazon.co.jp/", "https://evil.example/");
    assert_eq!(
        library_from_json(&foreign).unwrap_err().to_string(),
        "ストアの公式ページ以外へのリンクです"
    );
}

#[test]
fn the_shelf_is_kept_unless_turned_off() {
    use hondana_adapters::{PERSIST_OFF, PERSIST_ON, persists_by_choice};
    assert!(persists_by_choice(None));
    assert!(persists_by_choice(Some(PERSIST_ON)));
    assert!(!persists_by_choice(Some(PERSIST_OFF)));
    assert!(persists_by_choice(Some("other")));
    assert_eq!((PERSIST_ON, PERSIST_OFF), ("1", "0"));
}

#[test]
fn a_shelf_saved_with_sales_page_links_now_opens_the_reader() {
    let mut library = sample();
    library.replace_store(
        Store::Kobo,
        vec![kobo("abc", "別の本").build().unwrap()],
    );
    let old = library_to_json(&library)
        .replace(
            "https://read.amazon.co.jp/?asin=",
            "https://www.amazon.co.jp/dp/",
        )
        .replace(
            "https://books.rakuten.co.jp/e-book/kobo/library/",
            "https://books.rakuten.co.jp/rk/abc/",
        );
    assert!(old.contains("/dp/B07ABCDEF1") && old.contains("/rk/abc/"));
    assert_eq!(library_from_json(&old).unwrap(), library);
}

#[test]
fn a_saved_sales_page_of_another_book_is_still_rejected() {
    let json = library_to_json(&sample()).replace(
        "https://read.amazon.co.jp/?asin=B07ABCDEF1",
        "https://www.amazon.co.jp/dp/B07ABCDEF2",
    );
    assert!(library_from_json(&json).is_err());
}

#[test]
fn the_recent_place_survives_saving() {
    let mut library = hondana_domain::Library::default();
    library.replace_store(
        hondana_domain::Store::Kindle,
        vec![
            hondana_testkit::kindle("B000000001", "本")
                .recent(3)
                .build()
                .unwrap(),
        ],
    );
    let back = hondana_adapters::library_from_json(
        &hondana_adapters::library_to_json(&library),
    )
    .unwrap();
    assert_eq!(
        back.holdings(hondana_domain::Store::Kindle)
            .first()
            .and_then(hondana_domain::Holding::recent_rank),
        Some(3)
    );
}

#[test]
fn honto_books_survive_saving() {
    let mut library = Library::default();
    library.replace_store(
        Store::Honto,
        vec![
            hondana_testkit::honto("12345678", "架空の本")
                .build()
                .unwrap(),
        ],
    );
    let back = library_from_json(&library_to_json(&library)).unwrap();
    assert_eq!(back.count(Store::Honto), 1);
}

#[test]
fn the_saved_shelf_keeps_no_order_or_account_details_from_the_store() {
    use hondana_adapters::parse_from_store;
    let details = ["D01-0000000", "someone@example.com", "2026-01-01"];
    let [order, email, date] = details;
    let book = serde_json::json!({"asin": "B000000003", "title": "架空の本",
        "orderId": order, "customerEmail": email, "purchaseDate": date});
    let payload = serde_json::json!({"format": "hondana-import",
        "version": 1, "store": "kindle", "items": [book]});
    let found = parse_from_store(Store::Kindle, &payload.to_string()).unwrap();
    let mut shelf = Bookshelf::new(InMemoryRepository::default());
    shelf
        .read_store_list(Store::Kindle, found.holdings)
        .unwrap();
    let saved = library_to_json(&shelf.library());
    assert!(saved.contains("架空の本"));
    for detail in details {
        assert!(!saved.contains(detail), "{detail}");
    }
}

#[test]
fn samples_stay_samples_after_saving() {
    use hondana_domain::Store;
    let mut library = hondana_domain::Library::default();
    library.replace_store(
        Store::Kobo,
        vec![
            hondana_testkit::kobo("a", "買った本").build().unwrap(),
            hondana_testkit::kobo("s", "見本").sample().build().unwrap(),
        ],
    );
    let json = hondana_adapters::library_to_json(&library);
    assert_eq!(json.matches("sample").count(), 1);
    assert_eq!(hondana_adapters::library_from_json(&json).unwrap(), library);
}

#[test]
fn an_opening_the_store_has_not_caught_up_with_survives_a_restart() {
    use hondana_domain::{Store, StoreItemId, ViewQuery};
    let ordered = |id: &str, rank| {
        hondana_testkit::kindle(id, id)
            .recent(rank)
            .build()
            .unwrap()
    };
    let list = || vec![ordered("A", 0), ordered("B", 1), ordered("C", 2)];
    let mut library = hondana_domain::Library::default();
    library.replace_store(Store::Kindle, list());
    library.mark_opened(Store::Kindle, &StoreItemId::parse("C").unwrap());
    let json = hondana_adapters::library_to_json(&library);
    let mut restarted = hondana_adapters::library_from_json(&json).unwrap();
    assert_eq!(restarted, library);
    restarted.refresh_known(Store::Kindle, &list());
    assert_eq!(
        restarted.view(&ViewQuery::default())[0].title().as_str(),
        "C"
    );
}

fn restarted(library: &hondana_domain::Library) -> hondana_domain::Library {
    library_from_json(&library_to_json(library)).unwrap()
}

#[test]
fn restarting_changes_nothing_after_opening_books_of_several_stores() {
    use hondana_domain::StoreItemId;
    use hondana_testkit::{honto, kindle, kobo};
    let mut library = hondana_testkit::shelf([
        kindle("A", "A").recent(0),
        kindle("B", "B").recent(1),
        kindle("C", "C").recent(2),
        kobo("R", "R").recent(0),
        kobo("S", "S").recent(1),
        honto("1", "H"),
    ])
    .unwrap();
    let opened = [
        (Store::Kindle, "C"),
        (Store::Honto, "1"),
        (Store::Kobo, "S"),
    ];
    for (store, id) in opened {
        library.mark_opened(store, &StoreItemId::parse(id).unwrap());
    }
    let once = restarted(&library);
    assert_eq!(once, library);
    assert_eq!(restarted(&once), library);
}
