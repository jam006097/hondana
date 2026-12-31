#![allow(clippy::unwrap_used)]

use hondana_domain::{DomainError, Holding, HoldingDraft, HttpsUrl, Store, StoreItemId, Title};
use hondana_testkit::{kindle, kobo};

fn draft(store: Store, open_url: &str, cover_url: Option<&str>) -> HoldingDraft {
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

#[test]
fn holding_opens_only_the_official_store_page() {
    assert!(Holding::new(draft(Store::Kindle, "https://read.amazon.co.jp/?asin=B000000001", None)).is_ok());
    assert!(
        Holding::new(draft(
            Store::Kobo,
            "https://books.rakuten.co.jp/e-book/kobo/library/",
            None
        ))
        .is_ok()
    );
    assert_eq!(
        Holding::new(draft(
            Store::Kindle,
            "https://books.rakuten.co.jp/e-book/kobo/library/",
            None
        )),
        Err(DomainError::ForeignLink)
    );
    assert_eq!(
        Holding::new(draft(Store::Kobo, "https://evil.example/rk/x1/", None)),
        Err(DomainError::ForeignLink)
    );
}

#[test]
fn look_alike_hosts_are_not_official() {
    assert_eq!(
        Holding::new(draft(
            Store::Kindle,
            "https://read.amazon.co.jp.evil.example/?asin=B1",
            None
        )),
        Err(DomainError::ForeignLink)
    );
    assert_eq!(
        Holding::new(draft(Store::Kindle, "https://notread.amazon.co.jp/?asin=B1", None)),
        Err(DomainError::ForeignLink)
    );
}

#[test]
fn covers_come_only_from_the_store_image_hosts() {
    let ok = draft(
        Store::Kindle,
        "https://read.amazon.co.jp/?asin=B1",
        Some("https://m.media-amazon.com/c.jpg"),
    );
    assert!(Holding::new(ok).is_ok());
    let kobo_ok = draft(
        Store::Kobo,
        "https://books.rakuten.co.jp/e-book/kobo/library/",
        Some("https://thumbnail.image.rakuten.co.jp/c.jpg"),
    );
    assert!(Holding::new(kobo_ok).is_ok());
    let foreign = draft(
        Store::Kindle,
        "https://read.amazon.co.jp/?asin=B1",
        Some("https://thumbnail.image.rakuten.co.jp/c.jpg"),
    );
    assert_eq!(Holding::new(foreign), Err(DomainError::ForeignCover));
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
        .authors(&["山田 太郎"])
        .percent(42)
        .build()
        .unwrap();
    assert_eq!(book.store(), Store::Kindle);
    assert_eq!(book.open_url().as_str(), "https://read.amazon.co.jp/?asin=B000000001");
    assert_eq!(book.percent_read().map(hondana_domain::Percent::value), Some(42));
    let other = kobo("abc", "別の本")
        .cover("https://thumbnail.image.rakuten.co.jp/c.jpg")
        .build()
        .unwrap();
    assert_eq!(
        other.open_url().as_str(),
        "https://books.rakuten.co.jp/e-book/kobo/library/"
    );
    assert_eq!(
        other.cover_url().map(HttpsUrl::as_str),
        Some("https://thumbnail.image.rakuten.co.jp/c.jpg")
    );
}

#[test]
fn official_store_link_accepts_only_store_pages() {
    use hondana_domain::official_store_link;
    assert_eq!(
        official_store_link("https://read.amazon.co.jp/?asin=B000000001").map(|u| u.as_str().to_owned()),
        Some("https://read.amazon.co.jp/?asin=B000000001".to_owned())
    );
    assert!(official_store_link("https://books.rakuten.co.jp/e-book/kobo/library/").is_some());
    assert!(official_store_link("https://evil.example/").is_none());
    assert!(official_store_link("file:///etc/passwd").is_none());
    assert!(official_store_link("https://m.media-amazon.com/c.jpg").is_none());
}

#[test]
fn a_book_already_owned_never_opens_its_sales_page() {
    assert_eq!(
        Holding::new(draft(Store::Kindle, "https://www.amazon.co.jp/dp/B000000001", None)),
        Err(DomainError::ForeignLink)
    );
    assert_eq!(
        Holding::new(draft(Store::Kobo, "https://books.rakuten.co.jp/rk/x1/", None)),
        Err(DomainError::ForeignLink)
    );
}

#[test]
fn kindle_comics_open_in_the_comic_reader() {
    let comic = "https://read.amazon.co.jp/kindle-library/manga-wr/B000000001";
    assert!(Holding::new(draft(Store::Kindle, comic, None)).is_ok());
}

#[test]
fn honto_books_open_only_at_the_honto_bookshelf_and_show_honto_covers() {
    assert_eq!(Store::Honto.label(), "honto");
    assert_eq!(Store::ALL, [Store::Kindle, Store::Kobo, Store::Honto]);
    assert!(
        Holding::new(draft(
            Store::Honto,
            "https://honto.jp/my.html",
            Some("https://image.honto.jp/item/1/x.jpg")
        ))
        .is_ok()
    );
    assert_eq!(
        Holding::new(draft(Store::Honto, "https://honto.jp/ebook/pd_123.html", None)),
        Err(DomainError::ForeignLink)
    );
    assert_eq!(
        Holding::new(draft(Store::Honto, "https://honto.jp.evil.example/my/", None)),
        Err(DomainError::ForeignLink)
    );
    assert_eq!(
        Holding::new(draft(
            Store::Honto,
            "https://honto.jp/my.html",
            Some("https://evil.example/x.jpg")
        )),
        Err(DomainError::ForeignCover)
    );
}
