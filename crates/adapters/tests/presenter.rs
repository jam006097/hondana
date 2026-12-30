#![allow(clippy::unwrap_used)]

use hondana_adapters::presenter::{
    Bookmarklet, bookmarklet_program, card_model, counts_text, import_message, sort_from_value, store_from_value,
};
use hondana_domain::{Author, Holding, HttpsUrl, Library, Percent, SortKey, Store, StoreItemId, Title, ViewQuery};

fn holding(store: Store, url: &str, percent: Option<u8>) -> Holding {
    Holding {
        store,
        item_id: StoreItemId::parse("id").unwrap(),
        title: Title::parse("テスト駆動開発").unwrap(),
        authors: vec![Author::parse("Kent Beck").unwrap(), Author::parse("和田 卓人").unwrap()],
        cover_url: Some(HttpsUrl::parse("https://m.media-amazon.com/c.jpg").unwrap()),
        percent_read: percent.map(|p| Percent::new(p).unwrap()),
        open_url: HttpsUrl::parse(url).unwrap(),
    }
}

#[test]
fn card_model_lists_one_link_per_store() {
    let mut library = Library::default();
    library.replace_store(
        Store::Kindle,
        vec![holding(Store::Kindle, "https://www.amazon.co.jp/dp/B1", Some(42))],
    );
    library.replace_store(
        Store::Kobo,
        vec![holding(Store::Kobo, "https://books.rakuten.co.jp/rk/x/", None)],
    );
    let entry = library.view(&ViewQuery::default()).remove(0);
    let card = card_model(&entry);
    assert_eq!(card.title, "テスト駆動開発");
    assert_eq!(card.authors, "Kent Beck、和田 卓人");
    assert_eq!(card.cover_src.as_deref(), Some("https://m.media-amazon.com/c.jpg"));
    let labels: Vec<&str> = card.links.iter().map(|l| l.label.as_str()).collect();
    assert_eq!(labels, vec!["Kindleで開く（42%）", "楽天Koboで開く"]);
    assert_eq!(card.links[1].href, "https://books.rakuten.co.jp/rk/x/");
    assert_eq!(card.links[0].css_class, "badge kindle");
}

#[test]
fn import_message_mentions_skipped_items_only_when_any() {
    assert_eq!(import_message(Store::Kindle, 3, 0), "Kindleから3冊を取り込みました");
    assert_eq!(
        import_message(Store::Kobo, 3, 2),
        "楽天Koboから3冊を取り込みました（読めなかった2件は飛ばしました）"
    );
}

#[test]
fn counts_text_shows_each_store_and_shown_total() {
    assert_eq!(counts_text(5, 2, 6), "Kindle 5冊・楽天Kobo 2冊・表示 6冊");
}

#[test]
fn select_values_map_to_query_parts() {
    assert_eq!(sort_from_value("author"), SortKey::Author);
    assert_eq!(sort_from_value("anything"), SortKey::Title);
    assert_eq!(store_from_value("kindle"), Some(Store::Kindle));
    assert_eq!(store_from_value("kobo"), Some(Store::Kobo));
    assert_eq!(store_from_value("all"), None);
}

#[test]
fn bookmarklet_program_embeds_origin_as_a_safe_js_string() {
    let program = bookmarklet_program(Bookmarklet::Kindle, "function x(){}", "https://a.example/\u{2028}\"x");
    assert!(program.starts_with("(()=>{function x(){}\n"));
    assert!(program.ends_with("hondanaRunKindle(\"https://a.example/\\u2028\\\"x\", hondanaBrowserEnv());})()"));
}

#[test]
fn kobo_bookmarklet_calls_the_kobo_runner() {
    let program = bookmarklet_program(Bookmarklet::Kobo, "", "https://a.example");
    assert!(program.ends_with("hondanaRunKobo(\"https://a.example\", hondanaBrowserEnv());})()"));
}

#[test]
fn bookmarklet_labels_name_the_store() {
    assert_eq!(Bookmarklet::Kindle.label(), "Kindleの本棚を取り込む");
    assert_eq!(Bookmarklet::Kobo.label(), "楽天Koboの本棚を取り込む");
}
