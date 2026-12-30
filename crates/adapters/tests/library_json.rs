#![allow(clippy::unwrap_used)]

use hondana_adapters::{InMemoryRepository, library_from_json, library_to_json};
use hondana_application::{LibraryRepository, import_holdings};
use hondana_domain::{Author, Holding, HttpsUrl, Library, Percent, Store, StoreItemId, Title, ViewQuery};

fn sample() -> Library {
    let mut library = Library::default();
    library.replace_store(
        Store::Kindle,
        vec![Holding {
            store: Store::Kindle,
            item_id: StoreItemId::parse("B07ABCDEF1").unwrap(),
            title: Title::parse("本").unwrap(),
            authors: vec![Author::parse("著者").unwrap()],
            cover_url: Some(HttpsUrl::parse("https://m.media-amazon.com/x.jpg").unwrap()),
            percent_read: Some(Percent::new(10).unwrap()),
            open_url: HttpsUrl::parse("https://www.amazon.co.jp/dp/B07ABCDEF1").unwrap(),
        }],
    );
    library
}

#[test]
fn library_survives_json_round_trip() {
    let library = sample();
    assert_eq!(library_from_json(&library_to_json(&library)).unwrap(), library);
}

#[test]
fn tampered_json_is_rejected_by_domain_rules() {
    let json = library_to_json(&sample()).replace("https://www.amazon.co.jp", "javascript:alert(1)//");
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
    let json = library_to_json(&sample()).replace("https://www.amazon.co.jp/dp/", "https://evil.example/dp/");
    assert!(library_from_json(&json).is_err());
}

#[test]
fn saved_covers_from_unknown_hosts_are_rejected() {
    let json = library_to_json(&sample()).replace("https://m.media-amazon.com/", "https://evil.example/");
    assert!(library_from_json(&json).is_err());
}
