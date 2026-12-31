#![allow(clippy::unwrap_used)]

use hondana_domain::{
    DomainError, Holding, HoldingDraft, HttpsUrl, Store, StoreItemId, Title,
};
use hondana_testkit::{kindle, kobo};

fn draft(
    store: Store,
    open_url: &str,
    cover_url: Option<&str>,
) -> HoldingDraft {
    HoldingDraft {
        store,
        item_id: StoreItemId::parse("x1").unwrap(),
        title: Title::parse("架空の本").unwrap(),
        authors: vec![],
        cover_url: cover_url.map(|u| HttpsUrl::parse(u).unwrap()),
        percent_read: None,
        open_url: HttpsUrl::parse(open_url).unwrap(),
        recent_rank: None,
        store_place: None,
        opened_here: false,
        edition: hondana_domain::Edition::Owned,
    }
}

const KOBO_SHELF: &str = "https://books.rakuten.co.jp/e-book/kobo/library/";
const KINDLE_BOOK: &str = "https://read.amazon.co.jp/?asin=B000000001";
const KOBO_COVER: &str = "https://thumbnail.image.rakuten.co.jp/c.jpg";
const HONTO_SHELF: &str = "https://honto.jp/my.html";

fn refusal(
    store: Store,
    open_url: &str,
    cover: Option<&str>,
) -> Option<DomainError> {
    Holding::new(draft(store, open_url, cover)).err()
}

#[test]
fn holding_opens_only_the_official_store_page() {
    assert_eq!(refusal(Store::Kindle, KINDLE_BOOK, None), None);
    assert_eq!(refusal(Store::Kobo, KOBO_SHELF, None), None);
    for (store, elsewhere) in [
        (Store::Kindle, KOBO_SHELF),
        (Store::Kobo, "https://evil.example/rk/x1/"),
    ] {
        let foreign = Some(DomainError::ForeignLink);
        assert_eq!(refusal(store, elsewhere, None), foreign, "{elsewhere}");
    }
}

#[test]
fn look_alike_hosts_are_not_official() {
    for look_alike in [
        "https://read.amazon.co.jp.evil.example/?asin=B1",
        "https://notread.amazon.co.jp/?asin=B1",
    ] {
        assert_eq!(
            refusal(Store::Kindle, look_alike, None),
            Some(DomainError::ForeignLink)
        );
    }
}

#[test]
fn covers_come_only_from_the_store_image_hosts() {
    let kindle_cover = Some("https://m.media-amazon.com/c.jpg");
    assert_eq!(refusal(Store::Kindle, KINDLE_BOOK, kindle_cover), None);
    assert_eq!(refusal(Store::Kobo, KOBO_SHELF, Some(KOBO_COVER)), None);
    assert_eq!(
        refusal(Store::Kindle, KINDLE_BOOK, Some(KOBO_COVER)),
        Some(DomainError::ForeignCover)
    );
}

#[test]
fn store_decides_whether_a_cover_is_official() {
    let cover = HttpsUrl::parse("https://m.media-amazon.com/c.jpg").unwrap();
    assert!(Store::Kindle.is_official_cover(&cover));
    assert!(!Store::Kobo.is_official_cover(&cover));
}

#[test]
fn fixtures_build_valid_holdings_for_each_store() {
    let book = kindle("B000000001", "架空の本")
        .percent(42)
        .build()
        .unwrap();
    assert_eq!(book.store(), Store::Kindle);
    assert_eq!(book.open_url().as_str(), KINDLE_BOOK);
    let read = book.percent_read().map(hondana_domain::Percent::value);
    assert_eq!(read, Some(42));
    let other = kobo("abc", "別の本").cover(KOBO_COVER).build().unwrap();
    assert_eq!(other.open_url().as_str(), KOBO_SHELF);
    let cover = other.cover_url().map(HttpsUrl::as_str);
    assert_eq!(cover, Some(KOBO_COVER));
}

#[test]
fn official_store_link_accepts_only_store_pages() {
    use hondana_domain::official_store_link;
    assert_eq!(
        official_store_link("https://read.amazon.co.jp/?asin=B000000001")
            .map(|u| u.as_str().to_owned()),
        Some("https://read.amazon.co.jp/?asin=B000000001".to_owned())
    );
    assert!(
        official_store_link("https://books.rakuten.co.jp/e-book/kobo/library/")
            .is_some()
    );
    assert!(official_store_link("https://evil.example/").is_none());
    assert!(official_store_link("file:///etc/passwd").is_none());
    assert!(official_store_link("https://m.media-amazon.com/c.jpg").is_none());
}

#[test]
fn a_book_already_owned_never_opens_its_sales_page() {
    for (store, sales_page) in [
        (Store::Kindle, "https://www.amazon.co.jp/dp/B000000001"),
        (Store::Kobo, "https://books.rakuten.co.jp/rk/x1/"),
        (Store::Honto, "https://honto.jp/ebook/pd_123.html"),
    ] {
        let foreign = Some(DomainError::ForeignLink);
        assert_eq!(refusal(store, sales_page, None), foreign, "{sales_page}");
    }
}

#[test]
fn kindle_comics_open_in_the_comic_reader() {
    let comic = "https://read.amazon.co.jp/kindle-library/manga-wr/B000000001";
    assert!(Holding::new(draft(Store::Kindle, comic, None)).is_ok());
}

#[test]
fn honto_books_open_only_at_the_honto_bookshelf() {
    assert_eq!(Store::Honto.label(), "honto");
    assert_eq!(Store::ALL, [Store::Kindle, Store::Kobo, Store::Honto]);
    assert_eq!(refusal(Store::Honto, HONTO_SHELF, None), None);
    let look_alike = "https://honto.jp.evil.example/my/";
    assert_eq!(
        refusal(Store::Honto, look_alike, None),
        Some(DomainError::ForeignLink)
    );
}

#[test]
fn honto_books_show_only_honto_covers() {
    let official = Some("https://image.honto.jp/item/1/x.jpg");
    assert_eq!(refusal(Store::Honto, HONTO_SHELF, official), None);
    let elsewhere = Some("https://evil.example/x.jpg");
    assert_eq!(
        refusal(Store::Honto, HONTO_SHELF, elsewhere),
        Some(DomainError::ForeignCover)
    );
}
