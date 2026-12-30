#![allow(clippy::unwrap_used)]

use hondana_adapters::presenter::{
    Bookmarklet, StoreWindow, bookmarklet_program, card_model, counts_text, import_message, sort_from_value,
    store_from_value,
};
use hondana_domain::{Holding, Library, SortKey, Store, ViewQuery};
use hondana_testkit::{kindle, kobo};

fn book(store: Store, percent: Option<u8>) -> Holding {
    let builder = match store {
        Store::Kindle => kindle("B1", "テスト駆動開発").cover("https://m.media-amazon.com/c.jpg"),
        Store::Kobo => kobo("x", "テスト駆動開発").cover("https://thumbnail.image.rakuten.co.jp/c.jpg"),
    };
    let builder = builder.authors(&["Kent Beck", "和田 卓人"]);
    percent.map_or(builder.clone(), |p| builder.percent(p)).build().unwrap()
}

#[test]
fn card_model_lists_one_link_per_store() {
    let mut library = Library::default();
    library.replace_store(Store::Kindle, vec![book(Store::Kindle, Some(42))]);
    library.replace_store(Store::Kobo, vec![book(Store::Kobo, None)]);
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

#[test]
fn login_window_wording_names_the_store() {
    assert_eq!(StoreWindow::login_label(Store::Kindle), "Kindleにログイン");
    assert_eq!(StoreWindow::login_label(Store::Kobo), "楽天Koboにログイン");
    assert_eq!(StoreWindow::collect_label(Store::Kindle), "Kindleから読み込む");
    assert_eq!(StoreWindow::collect_label(Store::Kobo), "楽天Koboから読み込む");
    assert_eq!(StoreWindow::title(Store::Kindle), "Kindleにログイン（まとめ本棚）");
    assert_eq!(
        StoreWindow::login_needed_notice(Store::Kindle),
        "開いた窓でKindleにログインしてから、もう一度「Kindleから読み込む」を押してください"
    );
    assert_eq!(
        StoreWindow::collecting_notice(Store::Kobo),
        "楽天Koboの本棚を読み込んでいます…"
    );
    assert_eq!(
        StoreWindow::opened_notice(Store::Kindle),
        "開いた窓でKindleにログインし、本棚が出たら「Kindleから読み込む」を押してください"
    );
}

#[test]
fn the_saving_switch_says_when_the_shelf_disappears() {
    use hondana_adapters::presenter::persist_label;
    assert_eq!(
        persist_label(false),
        "この端末に保存する（オフならタブを閉じると消えます）"
    );
    assert_eq!(
        persist_label(true),
        "このパソコンに保存する（オフならアプリを閉じると消えます）"
    );
}

#[test]
fn an_empty_shelf_says_how_to_fill_it() {
    use hondana_adapters::presenter::empty_shelf_message;
    assert_eq!(
        empty_shelf_message(true, false),
        "まだ本がありません。上の「Kindleから読み込む」か「楽天Koboから読み込む」を押すと、ここに並びます。"
    );
    assert_eq!(
        empty_shelf_message(false, false),
        "まだ本がありません。上の手順でストアの本棚を取り込むと、ここに並びます。"
    );
}

#[test]
fn a_search_with_no_match_says_so() {
    use hondana_adapters::presenter::empty_shelf_message;
    assert_eq!(
        empty_shelf_message(true, true),
        "条件に合う本がありません。検索語や絞り込みを変えてください。"
    );
    assert_eq!(empty_shelf_message(false, true), empty_shelf_message(true, true));
}

#[test]
fn notices_look_different_when_something_went_wrong() {
    use hondana_adapters::presenter::Notice;
    let fine = Notice::info("取り込みました");
    let broken = Notice::error("読めませんでした");
    assert_eq!((fine.text(), fine.css_class()), ("取り込みました", "notice"));
    assert_eq!(
        (broken.text(), broken.css_class()),
        ("読めませんでした", "notice notice-error")
    );
    assert_eq!(Notice::default().text(), "");
    assert_eq!(Notice::default().css_class(), "notice");
}

#[test]
fn clearing_the_shelf_asks_for_a_second_press() {
    use hondana_adapters::presenter::clear_button_label;
    assert_eq!(clear_button_label(false), "本棚を空にする");
    assert_eq!(clear_button_label(true), "もう一度押すと空にします");
}

#[test]
fn the_privacy_line_names_where_the_list_stays() {
    use hondana_adapters::presenter::privacy_line;
    assert_eq!(
        privacy_line(false),
        "ストアのログイン情報は預かりません。本の一覧はこのブラウザの外へ送りません。"
    );
    assert_eq!(
        privacy_line(true),
        "ストアのログイン情報をアプリは扱いません。本の一覧はこのパソコンの外へ送りません。"
    );
}
