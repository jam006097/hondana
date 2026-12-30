use hondana_domain::{Author, DomainError, HttpsUrl, Percent, StoreItemId, Title};

#[test]
fn title_keeps_trimmed_text() {
    assert_eq!(Title::parse("  吾輩は猫である ").unwrap().as_str(), "吾輩は猫である");
}

#[test]
fn title_rejects_blank() {
    assert_eq!(Title::parse(" \u{3000} "), Err(DomainError::EmptyTitle));
}

#[test]
fn author_keeps_trimmed_text() {
    assert_eq!(Author::parse(" 夏目漱石 ").unwrap().as_str(), "夏目漱石");
}

#[test]
fn author_rejects_blank() {
    assert_eq!(Author::parse(""), Err(DomainError::EmptyAuthor));
}

#[test]
fn store_item_id_rejects_blank() {
    assert_eq!(StoreItemId::parse("  "), Err(DomainError::EmptyStoreItemId));
}

#[test]
fn https_url_accepts_https() {
    let url = HttpsUrl::parse("https://www.amazon.co.jp/dp/B000000000").unwrap();
    assert_eq!(url.as_str(), "https://www.amazon.co.jp/dp/B000000000");
    assert_eq!(url.host(), "www.amazon.co.jp");
}

#[test]
fn https_url_rejects_other_schemes() {
    for raw in [
        "http://example.com",
        "javascript:alert(1)",
        "data:text/html,x",
        "https://",
        "https:///path",
    ] {
        assert_eq!(HttpsUrl::parse(raw), Err(DomainError::NotHttpsUrl), "{raw}");
    }
}

#[test]
fn https_url_host_drops_port_and_userinfo_free() {
    assert_eq!(
        HttpsUrl::parse("https://books.rakuten.co.jp:443/rk/x").unwrap().host(),
        "books.rakuten.co.jp"
    );
    assert_eq!(
        HttpsUrl::parse("https://evil@books.rakuten.co.jp/x"),
        Err(DomainError::NotHttpsUrl)
    );
}

#[test]
fn percent_accepts_zero_to_hundred() {
    assert_eq!(Percent::new(0).unwrap().value(), 0);
    assert_eq!(Percent::new(100).unwrap().value(), 100);
    assert_eq!(Percent::new(101), Err(DomainError::PercentOutOfRange));
}
