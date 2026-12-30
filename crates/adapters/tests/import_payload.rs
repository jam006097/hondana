#![allow(clippy::unwrap_used)]

use hondana_adapters::{ImportError, parse_import, parse_message, store_for_origin};
use hondana_domain::Store;

fn kindle_payload(items: &str) -> String {
    format!(r#"{{"format":"hondana-import","version":1,"store":"kindle","items":[{items}]}}"#)
}

fn kobo_payload(items: &str) -> String {
    format!(r#"{{"format":"hondana-import","version":1,"store":"kobo","items":[{items}]}}"#)
}

#[test]
fn kindle_item_becomes_holding() {
    let json = kindle_payload(
        r#"{"asin":"B07ABCDEF1","title":"テスト駆動開発","authors":"Kent Beck:和田 卓人","productUrl":"https://m.media-amazon.com/images/I/x.jpg","percentageRead":42.4}"#,
    );
    let result = parse_import(&json).unwrap();
    assert_eq!(result.store, Store::Kindle);
    assert_eq!(result.skipped, 0);
    let h = &result.holdings[0];
    assert_eq!(h.item_id().as_str(), "B07ABCDEF1");
    assert_eq!(h.title().as_str(), "テスト駆動開発");
    assert_eq!(
        h.authors()
            .iter()
            .map(hondana_domain::Author::as_str)
            .collect::<Vec<_>>(),
        vec!["Kent Beck", "和田 卓人"]
    );
    assert_eq!(h.open_url().as_str(), "https://www.amazon.co.jp/dp/B07ABCDEF1");
    assert_eq!(
        h.cover_url().unwrap().as_str(),
        "https://m.media-amazon.com/images/I/x.jpg"
    );
    assert_eq!(h.percent_read().unwrap().value(), 42);
}

#[test]
fn kindle_authors_may_be_an_array() {
    let json = kindle_payload(r#"{"asin":"B07ABCDEF1","title":"本","authors":["A","  ","B"]}"#);
    let h = &parse_import(&json).unwrap().holdings[0];
    assert_eq!(
        h.authors()
            .iter()
            .map(hondana_domain::Author::as_str)
            .collect::<Vec<_>>(),
        vec!["A", "B"]
    );
}

#[test]
fn kindle_item_with_bad_asin_or_blank_title_is_skipped() {
    let json = kindle_payload(
        r#"{"asin":"short","title":"本"},{"asin":"B07ABCDEF1","title":"  "},{"asin":"B07ABCDEF2","title":"残る本"}"#,
    );
    let result = parse_import(&json).unwrap();
    assert_eq!(result.skipped, 2);
    assert_eq!(result.holdings.len(), 1);
}

#[test]
fn kindle_cover_from_unknown_host_is_dropped() {
    let json = kindle_payload(r#"{"asin":"B07ABCDEF1","title":"本","productUrl":"https://evil.example/x.jpg"}"#);
    assert_eq!(parse_import(&json).unwrap().holdings[0].cover_url(), None);
}

#[test]
fn kindle_out_of_range_progress_is_dropped() {
    let json = kindle_payload(r#"{"asin":"B07ABCDEF1","title":"本","percentageRead":150}"#);
    assert_eq!(parse_import(&json).unwrap().holdings[0].percent_read(), None);
}

#[test]
fn kobo_item_becomes_holding() {
    let json = kobo_payload(
        r#"{"id":"abc123","title":"楽天の本","authors":["著者"],"url":"https://books.rakuten.co.jp/rk/abc123/","coverUrl":"https://thumbnail.image.rakuten.co.jp/x.jpg"}"#,
    );
    let result = parse_import(&json).unwrap();
    assert_eq!(result.store, Store::Kobo);
    let h = &result.holdings[0];
    assert_eq!(h.open_url().as_str(), "https://books.rakuten.co.jp/rk/abc123/");
    assert_eq!(h.cover_url().unwrap().host(), "thumbnail.image.rakuten.co.jp");
}

#[test]
fn kobo_link_outside_rakuten_books_is_skipped() {
    let json = kobo_payload(
        r#"{"id":"a","title":"本","url":"https://evil.example/"},{"id":"b","title":"本","url":"javascript:alert(1)"}"#,
    );
    let result = parse_import(&json).unwrap();
    assert_eq!((result.holdings.len(), result.skipped), (0, 2));
}

#[test]
fn broken_or_foreign_payloads_are_errors() {
    assert_eq!(parse_import("not json"), Err(ImportError::InvalidJson));
    assert_eq!(
        parse_import(r#"{"format":"other","version":1,"store":"kindle","items":[]}"#),
        Err(ImportError::UnknownFormat)
    );
    assert_eq!(
        parse_import(r#"{"format":"hondana-import","version":2,"store":"kindle","items":[]}"#),
        Err(ImportError::UnsupportedVersion)
    );
    assert_eq!(
        parse_import(r#"{"format":"hondana-import","version":1,"store":"bookwalker","items":[]}"#),
        Err(ImportError::UnknownStore)
    );
}

#[test]
fn only_store_origins_are_trusted() {
    assert_eq!(store_for_origin("https://read.amazon.co.jp"), Some(Store::Kindle));
    assert_eq!(store_for_origin("https://books.rakuten.co.jp"), Some(Store::Kobo));
    assert_eq!(store_for_origin("https://read.amazon.co.jp.evil.example"), None);
    assert_eq!(store_for_origin("http://read.amazon.co.jp"), None);
}

#[test]
fn message_must_come_from_the_store_it_claims() {
    let json = kindle_payload(r#"{"asin":"B07ABCDEF1","title":"本"}"#);
    assert_eq!(
        parse_message("https://read.amazon.co.jp", &json)
            .unwrap()
            .holdings
            .len(),
        1
    );
    assert_eq!(
        parse_message("https://books.rakuten.co.jp", &json),
        Err(ImportError::OriginMismatch)
    );
    assert_eq!(
        parse_message("https://evil.example", &json),
        Err(ImportError::UntrustedOrigin)
    );
}

#[test]
fn kobo_contributors_text_is_split_on_slashes_and_commas() {
    let json = kobo_payload(
        r#"{"id":"a1b2c3","title":"架空の本","authors":"山田 太郎／佐藤 花子/鈴木、田中","url":"https://books.rakuten.co.jp/rk/a1b2c3/"}"#,
    );
    let h = &parse_import(&json).unwrap().holdings[0];
    assert_eq!(
        h.authors()
            .iter()
            .map(hondana_domain::Author::as_str)
            .collect::<Vec<_>>(),
        vec!["山田 太郎", "佐藤 花子", "鈴木", "田中"]
    );
}

#[test]
fn kobo_item_with_non_alphanumeric_id_is_skipped() {
    let json = kobo_payload(r#"{"id":"../x","title":"本","url":"https://books.rakuten.co.jp/rk/x/"}"#);
    let result = parse_import(&json).unwrap();
    assert_eq!((result.holdings.len(), result.skipped), (0, 1));
}
