#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use hondana_adapters::parse_import;
use hondana_domain::{Author, Store};
use hondana_local_sources::{LocalSourceError, mac_paths, read_kindle_mac, read_kobo_desktop};
use rusqlite::{Connection, params};

fn kindle_db(dir: &Path, rows: &[(&str, &str, Option<Vec<u8>>)]) -> PathBuf {
    let path = dir.join("BookData.sqlite");
    let db = Connection::open(&path).unwrap();
    db.execute_batch("CREATE TABLE ZBOOK (Z_PK INTEGER PRIMARY KEY, ZBOOKID VARCHAR, ZDISPLAYTITLE VARCHAR, ZSYNCMETADATAATTRIBUTES BLOB);")
        .unwrap();
    for (id, title, attributes) in rows {
        db.execute(
            "INSERT INTO ZBOOK (ZBOOKID, ZDISPLAYTITLE, ZSYNCMETADATAATTRIBUTES) VALUES (?1, ?2, ?3)",
            params![id, title, attributes],
        )
        .unwrap();
    }
    path
}

fn kobo_db(dir: &Path, rows: &[(&str, &str, &str, i64, i64, &str)]) -> PathBuf {
    let path = dir.join("Kobo.sqlite");
    let db = Connection::open(&path).unwrap();
    db.execute_batch(
        "CREATE TABLE content (ContentID TEXT, ContentType INTEGER, Accessibility INTEGER, ___UserID TEXT, Title TEXT, Attribution TEXT, CrossRevisionId TEXT);",
    )
    .unwrap();
    for (content_id, title, author, content_type, accessibility, user) in rows {
        let cross = format!("{content_id}-0000");
        db.execute(
            "INSERT INTO content VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![content_id, content_type, accessibility, user, title, author, cross],
        )
        .unwrap();
    }
    path
}

fn authors_plist(names: &[&str]) -> Vec<u8> {
    let mut dict = plist::Dictionary::new();
    dict.insert(
        "authors".to_owned(),
        plist::Value::Array(names.iter().map(|n| plist::Value::String((*n).to_owned())).collect()),
    );
    dict.insert("purchase_date".to_owned(), plist::Value::Integer(1_700_000_000.into()));
    let mut bytes = Vec::new();
    plist::Value::Dictionary(dict).to_writer_binary(&mut bytes).unwrap();
    bytes
}

fn author_names(authors: &[Author]) -> Vec<&str> {
    authors.iter().map(Author::as_str).collect()
}

#[test]
fn mac_paths_point_at_the_official_apps_data() {
    let paths = mac_paths(Path::new("/Users/ki"));
    assert_eq!(
        paths.kindle,
        PathBuf::from("/Users/ki/Library/Containers/com.amazon.Lassen/Data/Library/Protected/BookData.sqlite")
    );
    assert_eq!(
        paths.kobo,
        PathBuf::from("/Users/ki/Library/Application Support/Kobo/Kobo Desktop Edition/Kobo.sqlite")
    );
}

#[test]
fn kindle_rows_become_a_kindle_import_payload() {
    let dir = tempfile::tempdir().unwrap();
    let path = kindle_db(
        dir.path(),
        &[
            (
                "A:B000000001-0",
                "架空の本 1",
                Some(authors_plist(&["山田 太郎", "佐藤 花子"])),
            ),
            ("A:B000000002-0", "架空の本 2", None),
        ],
    );
    let result = parse_import(&read_kindle_mac(&path).unwrap()).unwrap();
    assert_eq!(result.store, Store::Kindle);
    assert_eq!(result.skipped, 0);
    let first = &result.holdings[0];
    assert_eq!(first.item_id().as_str(), "B000000001");
    assert_eq!(first.title().as_str(), "架空の本 1");
    assert_eq!(author_names(first.authors()), vec!["山田 太郎", "佐藤 花子"]);
    assert_eq!(first.open_url().as_str(), "https://www.amazon.co.jp/dp/B000000001");
    assert_eq!(result.holdings[1].authors().len(), 0);
}

#[test]
fn kindle_rows_that_are_not_store_books_are_left_out() {
    let dir = tempfile::tempdir().unwrap();
    let path = kindle_db(
        dir.path(),
        &[
            ("P:personal-doc", "自分の文書", None),
            ("A:B000000003-0", "架空の本 3", None),
        ],
    );
    let result = parse_import(&read_kindle_mac(&path).unwrap()).unwrap();
    assert_eq!(result.holdings.len(), 1);
    assert_eq!(result.skipped, 0);
}

#[test]
fn kindle_attributes_that_are_not_a_plist_give_no_authors() {
    let dir = tempfile::tempdir().unwrap();
    let path = kindle_db(
        dir.path(),
        &[("A:B000000004-0", "架空の本 4", Some(b"not a plist".to_vec()))],
    );
    let result = parse_import(&read_kindle_mac(&path).unwrap()).unwrap();
    assert_eq!(result.holdings[0].authors().len(), 0);
}

#[test]
fn kobo_books_become_a_kobo_import_payload() {
    let dir = tempfile::tempdir().unwrap();
    let path = kobo_db(
        dir.path(),
        &[
            ("aaaa1111", "架空の物語", "山田 太郎", 6, 1, "user"),
            ("bbbb2222", "章の行", "山田 太郎", 9, 1, "user"),
            ("cccc3333", "試し読み", "佐藤 花子", 6, 9, "user"),
            ("dddd4444", "消した本", "佐藤 花子", 6, 1, "removed"),
        ],
    );
    let result = parse_import(&read_kobo_desktop(&path).unwrap()).unwrap();
    assert_eq!(result.store, Store::Kobo);
    assert_eq!(result.holdings.len(), 1);
    let book = &result.holdings[0];
    assert_eq!(book.item_id().as_str(), "aaaa11110000");
    assert_eq!(book.open_url().as_str(), "https://books.rakuten.co.jp/rk/aaaa11110000/");
    assert_eq!(author_names(book.authors()), vec!["山田 太郎"]);
}

#[test]
fn reading_leaves_the_original_database_unchanged() {
    let dir = tempfile::tempdir().unwrap();
    let path = kobo_db(dir.path(), &[("aaaa1111", "架空の物語", "山田 太郎", 6, 1, "user")]);
    let before = std::fs::read(&path).unwrap();
    read_kobo_desktop(&path).unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), before);
}

#[test]
fn missing_files_say_which_app_is_not_found() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(
        read_kindle_mac(&dir.path().join("none.sqlite")),
        Err(LocalSourceError::NotFound(Store::Kindle))
    );
    assert_eq!(
        read_kobo_desktop(&dir.path().join("none.sqlite")),
        Err(LocalSourceError::NotFound(Store::Kobo))
    );
}

#[test]
fn unexpected_database_layout_is_reported_not_crashed() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("Kobo.sqlite");
    Connection::open(&path)
        .unwrap()
        .execute_batch("CREATE TABLE other (x TEXT);")
        .unwrap();
    assert!(matches!(
        read_kobo_desktop(&path),
        Err(LocalSourceError::Unreadable(Store::Kobo))
    ));
}

#[test]
fn errors_explain_themselves() {
    assert_eq!(
        LocalSourceError::NotFound(Store::Kindle).to_string(),
        "このパソコンにKindleアプリの本棚データが見つかりませんでした"
    );
    assert_eq!(
        LocalSourceError::Unreadable(Store::Kobo).to_string(),
        "楽天Koboアプリの本棚データを読めませんでした。アプリの更新で形が変わった可能性があります"
    );
}

#[test]
fn scan_reports_each_store_separately() {
    let dir = tempfile::tempdir().unwrap();
    let kobo = kobo_db(dir.path(), &[("aaaa1111", "架空の物語", "山田 太郎", 6, 1, "user")]);
    let paths = hondana_local_sources::LocalPaths {
        kindle: dir.path().join("none.sqlite"),
        kobo,
    };
    let results = hondana_local_sources::scan(&paths);
    assert_eq!(results.len(), 2);
    assert_eq!(results[0].store, Store::Kindle);
    assert_eq!(
        results[0].outcome,
        Err("このパソコンにKindleアプリの本棚データが見つかりませんでした".to_owned())
    );
    assert_eq!(results[1].store, Store::Kobo);
    assert_eq!(
        parse_import(results[1].outcome.as_ref().unwrap())
            .unwrap()
            .holdings
            .len(),
        1
    );
}

#[test]
fn books_still_in_the_write_ahead_log_are_read_too() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("Kobo.sqlite");
    let live = Connection::open(&path).unwrap();
    live.execute_batch(
        "PRAGMA journal_mode=WAL; PRAGMA wal_autocheckpoint=0;
         CREATE TABLE content (ContentID TEXT, ContentType INTEGER, Accessibility INTEGER, ___UserID TEXT, Title TEXT, Attribution TEXT, CrossRevisionId TEXT);
         INSERT INTO content VALUES ('w1', 6, 1, 'user', '書きかけの記録にある本', '山田 太郎', 'wwww1111');",
    )
    .unwrap();
    assert!(dir.path().join("Kobo.sqlite-wal").is_file());
    let result = parse_import(&read_kobo_desktop(&path).unwrap()).unwrap();
    assert_eq!(result.holdings.len(), 1);
    drop(live);
}
