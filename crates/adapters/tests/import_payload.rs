#![allow(clippy::unwrap_used)]

use hondana_adapters::{
    ImportError, ImportResult, parse_from_store, parse_import, store_for_origin,
};
use hondana_domain::{Author, Holding, Store};

fn payload(store: &str, items: &str) -> String {
    let head = r#""format":"hondana-import","version":1"#;
    format!(r#"{{{head},"store":"{store}","items":[{items}]}}"#)
}

fn kindle_payload(items: &str) -> String {
    payload("kindle", items)
}

fn kobo_payload(items: &str) -> String {
    payload("kobo", items)
}

fn authors(holding: &Holding) -> Vec<&str> {
    holding.authors().iter().map(Author::as_str).collect()
}

fn links(result: &ImportResult) -> Vec<&str> {
    let holdings = result.holdings.iter();
    holdings.map(|h| h.open_url().as_str()).collect()
}

const FULL_KINDLE_ITEM: &str = r#"{
    "asin": "B07ABCDEF1",
    "title": "テストの架空読本",
    "authors": "Kasora Name:山田 太郎",
    "productUrl": "https://m.media-amazon.com/images/I/x.jpg",
    "percentageRead": 42.4,
    "readerUrl":
        "https://read.amazon.co.jp/kindle-library/manga-wr/B07ABCDEF1"
}"#;

#[test]
fn kindle_item_becomes_holding() {
    let result = parse_import(&kindle_payload(FULL_KINDLE_ITEM)).unwrap();
    assert_eq!(result.store, Store::Kindle);
    assert_eq!(result.skipped, 0);
    let h = &result.holdings[0];
    assert_eq!(h.item_id().as_str(), "B07ABCDEF1");
    assert_eq!(h.title().as_str(), "テストの架空読本");
    assert_eq!(authors(h), ["Kasora Name", "山田 太郎"]);
    assert_eq!(
        h.open_url().as_str(),
        "https://read.amazon.co.jp/kindle-library/manga-wr/B07ABCDEF1"
    );
    assert_eq!(
        h.cover_url().unwrap().as_str(),
        "https://m.media-amazon.com/images/I/x.jpg"
    );
    assert_eq!(h.percent_read().unwrap().value(), 42);
}

#[test]
fn kindle_authors_may_be_an_array() {
    let json = kindle_payload(
        r#"{"asin":"B07ABCDEF1","title":"本","authors":["A","  ","B"]}"#,
    );
    let h = &parse_import(&json).unwrap().holdings[0];
    assert_eq!(authors(h), ["A", "B"]);
}

#[test]
fn kindle_item_with_bad_asin_or_blank_title_is_skipped() {
    let json = kindle_payload(
        r#"{"asin":"short","title":"本"},
            {"asin":"B07ABCDEF1","title":"  "},
            {"asin":"B07ABCDEF2","title":"残る本"}"#,
    );
    let result = parse_import(&json).unwrap();
    assert_eq!(result.skipped, 2);
    assert_eq!(result.holdings.len(), 1);
}

#[test]
fn kindle_cover_from_unknown_host_is_dropped() {
    let json = kindle_payload(
        r#"{"asin":"B07ABCDEF1","title":"本",
            "productUrl":"https://evil.example/x.jpg"}"#,
    );
    assert_eq!(parse_import(&json).unwrap().holdings[0].cover_url(), None);
}

#[test]
fn kindle_out_of_range_progress_is_dropped() {
    let json = kindle_payload(
        r#"{"asin":"B07ABCDEF1","title":"本","percentageRead":150}"#,
    );
    assert_eq!(
        parse_import(&json).unwrap().holdings[0].percent_read(),
        None
    );
}

#[test]
fn kobo_item_becomes_holding() {
    let json = kobo_payload(
        r#"{"id":"abc123","title":"楽天の本","authors":["山田 太郎"],
            "coverUrl":"https://thumbnail.image.rakuten.co.jp/x.jpg"}"#,
    );
    let result = parse_import(&json).unwrap();
    assert_eq!(result.store, Store::Kobo);
    let h = &result.holdings[0];
    assert_eq!(h.authors().len(), 1);
    assert_eq!(
        h.open_url().as_str(),
        "https://books.rakuten.co.jp/e-book/kobo/library/"
    );
    assert_eq!(
        h.cover_url().unwrap().host(),
        "thumbnail.image.rakuten.co.jp"
    );
}

#[test]
fn a_kobo_list_cannot_choose_where_its_books_open() {
    let json = kobo_payload(
        r#"{"id":"a","title":"本","url":"https://evil.example/"},
            {"id":"b","title":"本","url":"javascript:alert(1)"}"#,
    );
    let result = parse_import(&json).unwrap();
    assert_eq!(
        links(&result),
        vec!["https://books.rakuten.co.jp/e-book/kobo/library/"; 2]
    );
}

#[test]
fn an_unusable_kindle_reader_link_is_replaced_by_the_web_reader() {
    let unusable = [
        "https://evil.example/?asin=B07ABCDEF1",
        "https://www.amazon.co.jp/dp/B07ABCDEF1",
        "javascript:alert(1)",
        "https://read.amazon.co.jp/?asin=B07ABCDEF2",
    ];
    let missing = r#"{"asin":"B07ABCDEF1","title":"なし"}"#.to_owned();
    let items = unusable.map(|link| {
        let book = r#""asin":"B07ABCDEF1","title":"本""#;
        format!(r#"{{{book},"readerUrl":"{link}"}}"#)
    });
    for item in items.into_iter().chain([missing]) {
        let result = parse_import(&kindle_payload(&item)).unwrap();
        let reader = "https://read.amazon.co.jp/?asin=B07ABCDEF1";
        assert_eq!(links(&result), [reader], "{item}");
    }
}

#[test]
fn broken_or_foreign_payloads_are_errors() {
    let refused = |json: &str| parse_import(json).unwrap_err();
    let good = kindle_payload("");
    assert_eq!(refused("not json"), ImportError::InvalidJson);
    let other = good.replace("hondana-import", "other");
    assert_eq!(refused(&other), ImportError::UnknownFormat);
    let newer = good.replace("\"version\":1", "\"version\":2");
    assert_eq!(refused(&newer), ImportError::UnsupportedVersion);
    let unknown = payload("bookwalker", "");
    assert_eq!(refused(&unknown), ImportError::UnknownStore);
}

#[test]
fn only_store_origins_are_trusted() {
    assert_eq!(
        store_for_origin("https://read.amazon.co.jp"),
        Some(Store::Kindle)
    );
    assert_eq!(
        store_for_origin("https://books.rakuten.co.jp"),
        Some(Store::Kobo)
    );
    assert_eq!(
        store_for_origin("https://read.amazon.co.jp.evil.example"),
        None
    );
    assert_eq!(store_for_origin("http://read.amazon.co.jp"), None);
}

#[test]
fn a_list_must_come_from_the_store_it_claims() {
    let json = kindle_payload(r#"{"asin":"B07ABCDEF1","title":"本"}"#);
    assert_eq!(
        parse_from_store(Store::Kindle, &json)
            .unwrap()
            .holdings
            .len(),
        1
    );
    assert_eq!(
        parse_from_store(Store::Kobo, &json),
        Err(ImportError::OriginMismatch)
    );
}

#[test]
fn kobo_contributors_text_is_split_on_slashes_and_commas() {
    let json = kobo_payload(
        r#"{"id":"a1b2c3","title":"架空の本",
            "authors":"山田 太郎／佐藤 花子/鈴木、田中"}"#,
    );
    let h = &parse_import(&json).unwrap().holdings[0];
    assert_eq!(authors(h), ["山田 太郎", "佐藤 花子", "鈴木", "田中"]);
}

#[test]
fn kobo_item_with_non_alphanumeric_id_is_skipped() {
    let json = kobo_payload(r#"{"id":"../x","title":"本"}"#);
    let result = parse_import(&json).unwrap();
    assert_eq!((result.holdings.len(), result.skipped), (0, 1));
}

fn kindle_percent(raw: &str) -> Option<u8> {
    let json = kindle_payload(&format!(
        r#"{{"asin":"B07ABCDEF1","title":"本","percentageRead":{raw}}}"#
    ));
    parse_import(&json)
        .unwrap()
        .holdings
        .first()
        .and_then(hondana_domain::Holding::percent_read)
        .map(hondana_domain::Percent::value)
}

#[test]
fn kindle_progress_is_rounded_to_whole_percent() {
    assert_eq!(kindle_percent("0"), Some(0));
    assert_eq!(kindle_percent("42.4"), Some(42));
    assert_eq!(kindle_percent("42.5"), Some(43));
    assert_eq!(kindle_percent("99.6"), Some(100));
    assert_eq!(kindle_percent("100"), Some(100));
    assert_eq!(kindle_percent("-0.6"), None);
    assert_eq!(kindle_percent("100.6"), None);
}

#[test]
fn asin_must_be_ten_uppercase_letters_or_digits() {
    let json = kindle_payload(
        r#"{"asin":"B07ABCDEF1","title":"十桁"},
            {"asin":"b07abcdef1","title":"小文字"},
            {"asin":"B07ABCDEF12","title":"十一桁"},
            {"asin":"B07ABCDE-1","title":"記号"}"#,
    );
    let result = parse_import(&json).unwrap();
    assert_eq!(
        result
            .holdings
            .iter()
            .map(|h| h.title().as_str())
            .collect::<Vec<_>>(),
        vec!["十桁"]
    );
    assert_eq!(result.skipped, 3);
}

#[test]
fn import_errors_tell_the_user_what_to_do() {
    assert_eq!(
        ImportError::InvalidJson.to_string(),
        "JSONとして読めませんでした"
    );
    assert_eq!(
        ImportError::UnsupportedVersion.to_string(),
        "取り込みデータの版が違います。アプリを最新にしてください"
    );
    assert_eq!(
        ImportError::OriginMismatch.to_string(),
        "送り元のページとデータのストアが一致しません"
    );
    assert_eq!(
        ImportError::UnknownFormat.to_string(),
        "このアプリ用の取り込みデータではありません"
    );
    assert_eq!(
        ImportError::UnknownStore.to_string(),
        "対応していないストアです"
    );
}

#[test]
fn a_list_in_recent_order_remembers_each_book_place() {
    let json = r#"{"format":"hondana-import","version":1,
        "store":"kindle","order":"recent","items":[
        {"asin":"B000000001","title":"きのう読んだ"},
        {"asin":"bad","title":"読めない"},
        {"asin":"B000000002","title":"先週読んだ"}]}"#;
    let result = hondana_adapters::parse_import(json).unwrap();
    let places: Vec<Option<u32>> = result
        .holdings
        .iter()
        .map(hondana_domain::Holding::recent_rank)
        .collect();
    assert_eq!(places, vec![Some(0), Some(2)]);
}

#[test]
fn a_list_without_an_order_has_no_recent_place() {
    let json = kobo_payload(r#"{"id":"abc","title":"本"}"#);
    let result = parse_import(&json).unwrap();
    assert_eq!(
        result
            .holdings
            .first()
            .and_then(hondana_domain::Holding::recent_rank),
        None
    );
}

const HONTO_ITEMS: &str = r#"
    {"id":"12345678","title":"架空の本 1",
        "authors":"山田 太郎／佐藤 花子",
        "coverUrl":"https://image.honto.jp/item/1/a.jpg"},
    {"id":"not-a-number","title":"変な本"},
    {"id":"87654321","title":"表紙が外の本",
        "coverUrl":"https://evil.example/x.jpg"}"#;

#[test]
fn honto_books_open_the_honto_bookshelf() {
    let json = payload("honto", HONTO_ITEMS);
    let result = parse_from_store(Store::Honto, &json).unwrap();
    assert_eq!((result.store, result.skipped), (Store::Honto, 1));
    let shelf = "https://honto.jp/my/shelf.html";
    assert_eq!(links(&result), [shelf, shelf]);
    let [first, second] = &result.holdings[..] else {
        panic!("2冊のはず");
    };
    assert_eq!(authors(first), ["山田 太郎", "佐藤 花子"]);
    assert!(first.cover_url().is_some());
    assert_eq!(second.cover_url(), None);
}

#[test]
fn honto_lists_come_only_from_honto() {
    assert_eq!(store_for_origin("https://honto.jp"), Some(Store::Honto));
    assert_eq!(
        parse_from_store(Store::Kobo, &payload("honto", HONTO_ITEMS)),
        Err(ImportError::OriginMismatch)
    );
}

#[test]
fn samples_are_told_apart_from_bought_books() {
    for (store, id) in [("kobo", "id"), ("kindle", "asin")] {
        let items = format!(
            r#"{{"{id}":"B000000001","title":"買った本","sample":false}},
            {{"{id}":"B000000002","title":"見本","sample":true}},
            {{"{id}":"B000000003","title":"印の無い本"}}"#
        );
        let result = parse_import(&payload(store, &items)).unwrap();
        let counted = (result.holdings.len(), result.samples());
        assert_eq!(counted, (3, 1), "{store}");
    }
}

#[test]
fn the_number_of_samples_in_a_reply_is_counted() {
    let samples = |marks: &[bool]| {
        let items: Vec<String> = marks
            .iter()
            .zip(["a", "b", "c"])
            .map(|(sample, id)| {
                format!(r#"{{"id":"{id}","title":"本","sample":{sample}}}"#)
            })
            .collect();
        let json = kobo_payload(&items.join(","));
        parse_import(&json).unwrap().samples()
    };
    assert_eq!(samples(&[false, false]), 0);
    assert_eq!(samples(&[true, false, true]), 2);
}

#[test]
fn items_of_an_unexpected_shape_are_skipped_in_every_store() {
    let id = |store| match store {
        Store::Kindle => ("asin", "B07ABCDEF1"),
        Store::Kobo => ("id", "a1b2c3"),
        Store::Honto => ("id", "12345678"),
    };
    for store in Store::ALL {
        let (key, value) = id(store);
        let code = hondana_adapters::desktop::store_code(store);
        let items = format!(
            r#"null, 7, {{"title":"本"}}, {{"{key}":"{value}"}},
            {{"{key}":null,"title":"本"}}, {{"{key}":"{value}","title":7}},
            {{"{key}":"{value}","title":"残る本"}}"#
        );
        let json = format!(
            r#"{{"format":"hondana-import","version":1,
            "store":"{code}","items":[{items}]}}"#
        );
        let result = parse_import(&json).unwrap();
        assert_eq!((result.skipped, result.holdings.len()), (6, 1), "{code}");
    }
}
