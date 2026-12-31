use hondana_domain::{
    Author, DomainError, HttpsUrl, Percent, StoreItemId, Title,
};

#[test]
fn title_keeps_trimmed_text() {
    assert_eq!(
        Title::parse("  架空の猫の日記 ").unwrap().as_str(),
        "架空の猫の日記"
    );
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
    let url =
        HttpsUrl::parse("https://www.amazon.co.jp/dp/B000000000").unwrap();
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
        assert_eq!(
            HttpsUrl::parse(raw),
            Err(DomainError::NotHttpsUrl),
            "{raw}"
        );
    }
}

#[test]
fn https_url_host_drops_port_and_userinfo_free() {
    assert_eq!(
        HttpsUrl::parse("https://books.rakuten.co.jp:443/rk/x")
            .unwrap()
            .host(),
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

#[test]
fn https_url_rejects_spaces_control_and_quote_characters() {
    for raw in [
        "https://www.amazon.co.jp/dp/B0 1",
        "https://www.amazon.co.jp/dp/\u{7}",
        "https://www.amazon.co.jp/\"onmouseover",
        "https://www.amazon.co.jp/<script>",
        "https://www.amazon.co.jp/'x",
        "https://www.amazon.co.jp/\\x",
        "https://www.amazon.co.jp/`x",
    ] {
        assert_eq!(
            HttpsUrl::parse(raw),
            Err(DomainError::NotHttpsUrl),
            "{raw:?}"
        );
    }
}

#[test]
fn every_domain_error_explains_itself_in_japanese() {
    let errors = [
        DomainError::EmptyTitle,
        DomainError::EmptyAuthor,
        DomainError::EmptyStoreItemId,
        DomainError::NotHttpsUrl,
        DomainError::PercentOutOfRange,
        DomainError::ForeignLink,
        DomainError::ForeignCover,
    ];
    let messages: Vec<String> =
        errors.iter().map(ToString::to_string).collect();
    assert!(messages.iter().all(|m| !m.is_empty()));
    assert_eq!(messages[5], "ストアの公式ページ以外へのリンクです");
    let mut unique = messages.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), errors.len());
}
