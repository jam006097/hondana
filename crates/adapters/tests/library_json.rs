#![allow(clippy::unwrap_used)]

use hondana_adapters::{InMemoryRepository, library_from_json, library_to_json};
use hondana_application::{LibraryRepository, import_holdings};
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
    assert_eq!(library_from_json(&library_to_json(&library)).unwrap(), library);
}

#[test]
fn tampered_json_is_rejected_by_domain_rules() {
    let json = library_to_json(&sample()).replace("https://read.amazon.co.jp", "javascript:alert(1)//");
    assert!(library_from_json(&json).is_err());
}

#[test]
fn in_memory_repository_round_trips() {
    let mut repo = InMemoryRepository::default();
    import_holdings(&mut repo, Store::Kindle, sample().holdings(Store::Kindle).to_vec()).unwrap();
    assert_eq!(repo.load().unwrap().view(&ViewQuery::default()).len(), 1);
}

#[test]
fn saved_links_must_still_point_to_the_store() {
    let json = library_to_json(&sample()).replace("https://read.amazon.co.jp/", "https://evil.example/");
    assert!(library_from_json(&json).is_err());
}

#[test]
fn saved_covers_from_unknown_hosts_are_rejected() {
    let json = library_to_json(&sample()).replace("https://m.media-amazon.com/", "https://evil.example/");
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
    let unknown = library_to_json(&sample()).replace(r#""store":"kindle""#, r#""store":"other""#);
    assert_eq!(
        library_from_json(&unknown).unwrap_err().to_string(),
        "保存データに知らないストアがあります"
    );
    let foreign = library_to_json(&sample()).replace("https://read.amazon.co.jp/", "https://evil.example/");
    assert_eq!(
        library_from_json(&foreign).unwrap_err().to_string(),
        "ストアの公式ページ以外へのリンクです"
    );
}

#[test]
fn the_web_version_saves_nothing_until_asked() {
    use hondana_adapters::persists_by_choice;
    assert!(!persists_by_choice(None, false));
    assert!(persists_by_choice(Some("1"), false));
    assert!(!persists_by_choice(Some("0"), false));
}

#[test]
fn the_desktop_version_keeps_the_shelf_unless_turned_off() {
    use hondana_adapters::persists_by_choice;
    assert!(persists_by_choice(None, true));
    assert!(persists_by_choice(Some("1"), true));
    assert!(!persists_by_choice(Some("0"), true));
    assert!(persists_by_choice(Some("other"), true));
}

#[test]
fn turning_saving_off_is_remembered_only_where_saving_is_the_default() {
    use hondana_adapters::opt_out_marker;
    assert_eq!(opt_out_marker(false), None);
    assert_eq!(opt_out_marker(true), Some("0"));
}

#[test]
fn a_shelf_saved_with_sales_page_links_now_opens_the_reader() {
    let mut library = sample();
    library.replace_store(Store::Kobo, vec![kobo("abc", "別の本").build().unwrap()]);
    let old = library_to_json(&library)
        .replace("https://read.amazon.co.jp/?asin=", "https://www.amazon.co.jp/dp/")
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
        vec![hondana_testkit::kindle("B000000001", "本").recent(3).build().unwrap()],
    );
    let back = hondana_adapters::library_from_json(&hondana_adapters::library_to_json(&library)).unwrap();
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
        vec![hondana_testkit::honto("12345678", "架空の本").build().unwrap()],
    );
    let back = library_from_json(&library_to_json(&library)).unwrap();
    assert_eq!(back.count(Store::Honto), 1);
}
