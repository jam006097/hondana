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
        Store::Honto => hondana_testkit::honto("1", "テスト駆動開発"),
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
    assert_eq!(card.links[1].href, "https://books.rakuten.co.jp/e-book/kobo/library/");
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
    let mut library = Library::default();
    library.replace_store(
        Store::Kindle,
        ["B1", "B2"].map(|id| kindle(id, id).build().unwrap()).to_vec(),
    );
    library.replace_store(Store::Kobo, vec![kobo("k1", "k1").build().unwrap()]);
    assert_eq!(counts_text(&library, 3), "Kindle 2冊・楽天Kobo 1冊・表示 3冊");
}

#[test]
fn select_values_map_to_query_parts() {
    assert_eq!(sort_from_value("author"), SortKey::Author);
    assert_eq!(sort_from_value("title"), SortKey::Title);
    assert_eq!(sort_from_value("anything"), SortKey::Recent);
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
    assert_eq!(Bookmarklet::Honto.label(), "hontoの本棚を取り込む");
    let program = bookmarklet_program(Bookmarklet::Honto, "", "https://a.example");
    assert!(program.ends_with("hondanaRunHonto(\"https://a.example\", hondanaBrowserEnv());})()"));
}

#[test]
fn login_window_wording_names_the_store() {
    assert_eq!(StoreWindow::login_label(Store::Kindle), "Kindleにログイン");
    assert_eq!(StoreWindow::login_label(Store::Kobo), "楽天Koboにログイン");
    assert_eq!(StoreWindow::collect_label(Store::Kindle), "Kindleから読み込む");
    assert_eq!(StoreWindow::collect_label(Store::Kobo), "楽天Koboから読み込む");
    assert_eq!(
        StoreWindow::title(Store::Kindle),
        "Kindleにログイン（電子書籍まとめ本棚）"
    );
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
        "まだ本がありません。上の「…から読み込む」を押すと、ここに並びます。"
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

fn shelf_items(grouping: hondana_domain::Grouping) -> Vec<hondana_adapters::presenter::ShelfItemModel> {
    use hondana_adapters::presenter::shelf_item_model;
    use hondana_domain::group_entries;
    let mut library = Library::default();
    let volume = |id: &str, title: &str| kindle(id, title).authors(&["山田", "佐藤"]);
    let holdings = vec![
        volume("B1", "架空の冒険 1")
            .cover("https://m.media-amazon.com/1.jpg")
            .build()
            .unwrap(),
        volume("B2", "架空の冒険 2").build().unwrap(),
        kindle("B3", "別の本").build().unwrap(),
    ];
    library.replace_store(Store::Kindle, holdings);
    group_entries(library.view(&ViewQuery::default()), grouping)
        .iter()
        .map(shelf_item_model)
        .collect()
}

#[test]
fn a_series_shows_its_name_count_authors_and_covers() {
    use hondana_adapters::presenter::ShelfItemModel;
    let items = shelf_items(hondana_domain::Grouping::Series);
    assert!(matches!(&items[0], ShelfItemModel::Book(card) if card.title == "別の本"));
    assert!(matches!(&items[1], ShelfItemModel::Bundle(bundle)
        if bundle.name == "架空の冒険"
            && bundle.summary == "2冊・山田、佐藤"
            && bundle.count_label == "2冊"
            && bundle.authors == "山田、佐藤"
            && bundle.covers == ["https://m.media-amazon.com/1.jpg"]
            && bundle.cards.len() == 2));
}

#[test]
fn an_author_group_shows_the_author_once() {
    use hondana_adapters::presenter::ShelfItemModel;
    let items = shelf_items(hondana_domain::Grouping::Author);
    assert!(matches!(&items[1], ShelfItemModel::Bundle(bundle) if bundle.name == "山田" && bundle.summary == "2冊"));
}

#[test]
fn a_series_without_authors_shows_only_the_count() {
    use hondana_adapters::presenter::{ShelfItemModel, shelf_item_model};
    use hondana_domain::{Grouping, group_entries};
    let mut library = Library::default();
    library.replace_store(
        Store::Kindle,
        vec![
            kindle("B1", "架空の冒険 1").build().unwrap(),
            kindle("B2", "架空の冒険 2").build().unwrap(),
        ],
    );
    let groups = group_entries(library.view(&ViewQuery::default()), Grouping::Series);
    assert!(matches!(shelf_item_model(&groups[0]), ShelfItemModel::Bundle(bundle) if bundle.summary == "2冊"));
}

#[test]
fn the_shown_count_is_books_not_groups() {
    use hondana_adapters::presenter::shown_books;
    assert_eq!(shown_books(&shelf_items(hondana_domain::Grouping::Series)), 3);
    assert_eq!(shown_books(&shelf_items(hondana_domain::Grouping::Separate)), 3);
}

#[test]
fn grouping_choices_map_to_groupings_and_start_with_the_default() {
    use hondana_adapters::presenter::{GROUPING_CHOICES, grouping_from_value};
    use hondana_domain::Grouping;
    let chosen: Vec<(Grouping, &str)> = GROUPING_CHOICES
        .iter()
        .map(|(value, label)| (grouping_from_value(value), *label))
        .collect();
    assert_eq!(
        chosen,
        vec![
            (Grouping::Series, "シリーズでまとめる"),
            (Grouping::Author, "作者でまとめる"),
            (Grouping::Separate, "まとめない"),
        ]
    );
    assert_eq!(grouping_from_value("anything"), Grouping::default());
}

#[test]
fn a_bundle_stacks_at_most_three_covers_from_the_front() {
    use hondana_adapters::presenter::{ShelfItemModel, shelf_item_model};
    use hondana_domain::{Grouping, group_entries};
    let mut library = Library::default();
    let volumes = (1..=5)
        .map(|n| {
            kindle(&format!("B{n}"), &format!("架空の冒険 {n}"))
                .cover(&format!("https://m.media-amazon.com/{n}.jpg"))
                .build()
                .unwrap()
        })
        .collect();
    library.replace_store(Store::Kindle, volumes);
    let groups = group_entries(library.view(&ViewQuery::default()), Grouping::Series);
    let stacked = [1, 2, 3].map(|n| format!("https://m.media-amazon.com/{n}.jpg"));
    assert!(matches!(shelf_item_model(&groups[0]), ShelfItemModel::Bundle(bundle) if bundle.covers == stacked));
}

#[test]
fn an_opened_bundle_is_found_again_by_its_key() {
    use hondana_adapters::presenter::{ShelfItemModel, find_bundle};
    let items = shelf_items(hondana_domain::Grouping::Series);
    let key = items
        .iter()
        .find_map(|item| match item {
            ShelfItemModel::Bundle(bundle) => Some(bundle.key.clone()),
            ShelfItemModel::Book(_) => None,
        })
        .unwrap();
    assert_eq!(find_bundle(&items, &key).unwrap().name, "架空の冒険");
    assert_eq!(find_bundle(&items, "架空の冒険"), None);
}

#[test]
fn series_with_the_same_name_by_different_authors_have_different_keys() {
    use hondana_adapters::presenter::{ShelfItemModel, shelf_item_model};
    use hondana_domain::{Grouping, group_entries};
    let mut library = Library::default();
    let volumes = [
        ("B1", 1, "山田"),
        ("B2", 2, "山田"),
        ("B3", 1, "佐藤"),
        ("B4", 2, "佐藤"),
    ]
    .map(|(id, n, author)| {
        kindle(id, &format!("架空の冒険 {n}"))
            .authors(&[author])
            .build()
            .unwrap()
    })
    .to_vec();
    library.replace_store(Store::Kindle, volumes);
    let keys: std::collections::BTreeSet<String> = group_entries(library.view(&ViewQuery::default()), Grouping::Series)
        .iter()
        .map(shelf_item_model)
        .filter_map(|item| match item {
            ShelfItemModel::Bundle(bundle) => Some(bundle.key),
            ShelfItemModel::Book(_) => None,
        })
        .collect();
    assert_eq!(keys.len(), 2);
}

#[test]
fn a_card_shows_reading_progress_and_only_kobo_books_open_through_the_kobo_reader() {
    let mut library = Library::default();
    library.replace_store(Store::Kindle, vec![kindle("B1", "本").percent(42).build().unwrap()]);
    library.replace_store(Store::Kobo, vec![kobo("abc", "本").build().unwrap()]);
    let card = card_model(&library.view(&ViewQuery::default())[0]);
    assert_eq!(card.progress.as_deref(), Some("42%"));
    let names: Vec<(&str, Option<&str>)> = card
        .links
        .iter()
        .map(|link| (link.store_name, link.kobo_book.as_deref()))
        .collect();
    assert_eq!(names, vec![("Kindle", None), ("楽天Kobo", Some("abc"))]);
}

#[test]
fn a_notice_knows_whether_it_is_empty_and_whether_it_is_an_error() {
    use hondana_adapters::presenter::Notice;
    let seen = [
        Notice::default(),
        Notice::info("開いています"),
        Notice::error("開けません"),
    ]
    .map(|notice| (notice.is_empty(), notice.is_error()));
    assert_eq!(seen, [(true, false), (false, false), (false, true)]);
}

fn store_labels(library: &hondana_domain::Library) -> Vec<(String, Vec<String>)> {
    use hondana_adapters::presenter::{ShelfItemModel, shelf_item_model};
    use hondana_domain::{Grouping, ViewQuery, group_entries};
    group_entries(library.view(&ViewQuery::default()), Grouping::Series)
        .iter()
        .filter_map(|group| match shelf_item_model(group) {
            ShelfItemModel::Bundle(series) => Some(series),
            ShelfItemModel::Book(_) => None,
        })
        .map(|series| (series.count_label, series.stores.into_iter().map(|s| s.label).collect()))
        .collect()
}

#[test]
fn a_series_shows_how_many_books_each_store_has() {
    let mut library = hondana_domain::Library::default();
    let kindle_book = |id, title| hondana_testkit::kindle(id, title).authors(&["山田"]).build().unwrap();
    let kobo_book = |id, title| hondana_testkit::kobo(id, title).authors(&["山田"]).build().unwrap();
    library.replace_store(
        Store::Kindle,
        vec![kindle_book("B1", "架空の冒険 1"), kindle_book("B2", "架空の冒険 2")],
    );
    library.replace_store(Store::Kobo, vec![kobo_book("k2", "架空の冒険（２）")]);
    let both = vec!["Kindle 2冊".to_owned(), "楽天Kobo 1冊".to_owned()];
    assert_eq!(store_labels(&library), [("2冊".to_owned(), both)]);

    library.replace_store(Store::Kobo, Vec::new());
    assert_eq!(
        store_labels(&library),
        [("2冊".to_owned(), vec!["Kindle 2冊".to_owned()])]
    );
}

#[test]
fn the_app_is_called_by_what_it_does() {
    use hondana_adapters::presenter::APP_NAME;
    assert_eq!(APP_NAME, "電子書籍まとめ本棚");
    assert!(StoreWindow::READER_TITLE.ends_with("（電子書籍まとめ本棚）"));
    assert!(StoreWindow::KINDLE_READER_TITLE.ends_with("（電子書籍まとめ本棚）"));
}

#[test]
fn every_question_mark_has_a_title_and_an_answer_for_both_versions() {
    use hondana_adapters::presenter::HelpTopic;
    for topic in HelpTopic::ALL {
        for desktop in [false, true] {
            let help = topic.help(desktop);
            assert!(!help.title.is_empty(), "{topic:?}");
            assert!(help.body.chars().count() >= 20, "{topic:?}");
            assert!(help.body.chars().count() <= 160, "{topic:?} は短く: {}", help.body);
        }
        assert!(topic.button_label().starts_with('「'), "{topic:?}");
        assert!(topic.button_label().ends_with("」の説明"), "{topic:?}");
    }
}

#[test]
fn help_speaks_about_the_version_in_use() {
    use hondana_adapters::presenter::HelpTopic;
    assert!(HelpTopic::Import.help(false).body.contains("ブックマーク"));
    assert!(HelpTopic::Import.help(true).body.contains("読み込む"));
    assert!(HelpTopic::Saving.help(false).body.contains("ブラウザ"));
    assert!(HelpTopic::Saving.help(true).body.contains("パソコン"));
    assert!(HelpTopic::Privacy.help(true).body.contains("ログイン情報"));
    assert!(HelpTopic::Privacy.help(false).body.contains("ログイン情報"));
}

#[test]
fn help_topics_have_distinct_keys() {
    use hondana_adapters::presenter::HelpTopic;
    let keys: std::collections::BTreeSet<&str> = HelpTopic::ALL.iter().map(|t| t.key()).collect();
    assert_eq!(keys.len(), HelpTopic::ALL.len());
}

#[test]
fn store_filters_show_how_many_books_each_has() {
    use hondana_adapters::presenter::store_filters;
    let mut library = Library::default();
    library.replace_store(
        Store::Kindle,
        ["B1", "B2", "B3"].map(|id| kindle(id, id).build().unwrap()).to_vec(),
    );
    library.replace_store(
        Store::Kobo,
        ["k1", "k2"].map(|id| kobo(id, id).build().unwrap()).to_vec(),
    );
    let chips = store_filters(&library);
    let shown: Vec<(&str, String)> = chips.iter().map(|c| (c.value, c.label.clone())).collect();
    assert_eq!(
        shown,
        vec![
            ("all", String::from("すべて")),
            ("kindle", String::from("Kindle 3")),
            ("kobo", String::from("楽天Kobo 2")),
        ]
    );
    assert_eq!(
        chips.iter().map(|c| c.store).collect::<Vec<_>>(),
        vec![None, Some(Store::Kindle), Some(Store::Kobo)]
    );
    assert!(chips.iter().all(|c| c.value != "honto"), "本の無いストアは出さない");
}

#[test]
fn opening_a_book_says_what_is_happening_so_waiting_does_not_look_broken() {
    assert_eq!(StoreWindow::opening_book(Store::Kindle), "Kindleで本を開いています…");
    assert_eq!(
        StoreWindow::opening_book(Store::Kobo),
        "楽天Koboで本を開いています。準備に数秒かかることがあります…"
    );
}

#[test]
fn sort_choices_start_with_recently_opened() {
    use hondana_adapters::presenter::SORT_CHOICES;
    assert_eq!(SORT_CHOICES.first(), Some(&("recent", "最近開いた順")));
    for (value, _) in SORT_CHOICES {
        assert_eq!(sort_from_value(value) == SortKey::default(), value == "recent");
    }
}

#[test]
fn a_quiet_check_asks_before_changing_the_shelf() {
    use hondana_adapters::presenter::NewBooks;
    use hondana_domain::StoreChange;
    assert_eq!(
        NewBooks::question(Store::Kindle, StoreChange { added: 2, gone: 0 }),
        "Kindleで新しい本が2冊見つかりました。本棚に反映しますか？"
    );
    assert_eq!(
        NewBooks::question(Store::Kobo, StoreChange { added: 0, gone: 3 }),
        "楽天Koboの本棚から3冊なくなっていました。本棚に反映しますか？"
    );
    assert_eq!(
        NewBooks::question(Store::Kobo, StoreChange { added: 1, gone: 1 }),
        "楽天Koboで新しい本が1冊、なくなった本が1冊ありました。本棚に反映しますか？"
    );
    assert_eq!(NewBooks::ACCEPT, "反映する");
    assert_eq!(NewBooks::DECLINE, "今はしない");
    assert!(NewBooks::check_every() >= std::time::Duration::from_mins(15));
}

#[test]
fn the_import_area_says_new_purchases_need_another_read() {
    use hondana_adapters::presenter::refresh_hint;
    assert_eq!(
        refresh_hint(true),
        "新しく買った本は、アプリを開いている間に自動で確かめ、反映する前にお知らせします。すぐ反映したい時は「読み込む」を押してください。"
    );
    assert_eq!(
        refresh_hint(false),
        "新しく買った本は、もう一度ストアのページでブックマークを押すと加わります。"
    );
}

#[test]
fn honto_books_are_named_and_opened_as_honto() {
    use hondana_adapters::presenter::{card_model, store_from_value};
    let mut library = Library::default();
    library.replace_store(
        Store::Honto,
        vec![hondana_testkit::honto("123", "架空の本").build().unwrap()],
    );
    let entries = library.view(&ViewQuery::default());
    let card = card_model(entries.first().unwrap());
    let link = card.links.first().unwrap();
    assert_eq!(
        (link.label.as_str(), link.store_name, link.css_class),
        ("hontoで開く", "honto", "badge honto")
    );
    assert_eq!(link.kobo_book, None);
    assert_eq!(store_from_value("honto"), Some(Store::Honto));
    assert_eq!(StoreWindow::opening_book(Store::Honto), "hontoの本棚を開いています…");
}

#[test]
fn the_count_line_names_only_stores_that_have_books() {
    let mut library = Library::default();
    assert_eq!(counts_text(&library, 0), "表示 0冊");
    library.replace_store(Store::Honto, vec![hondana_testkit::honto("1", "本").build().unwrap()]);
    library.replace_store(Store::Kindle, vec![kindle("B1", "本").build().unwrap()]);
    assert_eq!(counts_text(&library, 2), "Kindle 1冊・honto 1冊・表示 2冊");
}

#[test]
fn a_series_tile_says_which_volumes_are_missing() {
    use hondana_adapters::presenter::missing_volumes_text;
    assert_eq!(missing_volumes_text(&[]), None);
    assert_eq!(missing_volumes_text(&[3]), Some(String::from("3巻が抜けています")));
    assert_eq!(
        missing_volumes_text(&[3, 4, 6]),
        Some(String::from("3・4・6巻が抜けています"))
    );
    assert_eq!(
        missing_volumes_text(&[2, 3, 4, 5, 6, 7, 9]),
        Some(String::from("2・3・4・5・6巻など7冊が抜けています"))
    );
}

#[test]
fn only_series_tiles_carry_missing_volumes() {
    use hondana_adapters::presenter::ShelfItemModel;
    let mut library = Library::default();
    library.replace_store(
        Store::Kindle,
        ["1", "2", "4", "5"]
            .map(|n| {
                kindle(&format!("B{n}"), &format!("架空の冒険 {n}"))
                    .authors(&["山田"])
                    .build()
                    .unwrap()
            })
            .to_vec(),
    );
    let series = shelf_items_of(&library, hondana_domain::Grouping::Series);
    let author = shelf_items_of(&library, hondana_domain::Grouping::Author);
    let missing = |items: &[ShelfItemModel]| match items.first() {
        Some(ShelfItemModel::Bundle(bundle)) => bundle.missing.clone(),
        _ => None,
    };
    assert_eq!(missing(&series), Some(String::from("3巻が抜けています")));
    assert_eq!(missing(&author), None);
}

fn shelf_items_of(
    library: &Library,
    grouping: hondana_domain::Grouping,
) -> Vec<hondana_adapters::presenter::ShelfItemModel> {
    hondana_domain::group_entries(library.view(&ViewQuery::default()), grouping)
        .iter()
        .map(hondana_adapters::presenter::shelf_item_model)
        .collect()
}

#[test]
fn recently_opened_books_get_their_own_row_of_at_most_eight() {
    use hondana_adapters::presenter::{RECENT_ROW_LIMIT, recent_row};
    let mut library = Library::default();
    let mut books: Vec<Holding> = (0..12_u32)
        .map(|n| {
            kindle(&format!("B{n:09}"), &format!("本{n:02}"))
                .recent(n)
                .build()
                .unwrap()
        })
        .collect();
    books.push(kindle("B999999999", "位置の無い本").build().unwrap());
    library.replace_store(Store::Kindle, books);
    let row = recent_row(&library.view(&ViewQuery::default()));
    assert_eq!(RECENT_ROW_LIMIT, 8);
    assert_eq!(
        row.iter().map(|card| card.title.as_str()).collect::<Vec<_>>(),
        ["本00", "本01", "本02", "本03", "本04", "本05", "本06", "本07"]
    );

    let mut old = Library::default();
    old.replace_store(Store::Kindle, vec![kindle("B1", "前の版の本").build().unwrap()]);
    assert_eq!(recent_row(&old.view(&ViewQuery::default())), Vec::new());
}

#[test]
fn exactly_five_missing_volumes_are_all_named() {
    use hondana_adapters::presenter::missing_volumes_text;
    assert_eq!(
        missing_volumes_text(&[2, 3, 4, 5, 6]),
        Some(String::from("2・3・4・5・6巻が抜けています"))
    );
}

#[test]
fn a_question_mark_is_named_after_what_it_explains() {
    use hondana_adapters::presenter::HelpTopic;
    assert_eq!(HelpTopic::Grouping.button_label(), "「まとめ方」の説明");
    assert_eq!(HelpTopic::Saving.help(true).title, "保存");
}

#[test]
fn the_first_quiet_check_waits_until_the_app_has_settled() {
    use hondana_adapters::presenter::NewBooks;
    assert!(NewBooks::first_check_after() >= std::time::Duration::from_secs(10));
    assert!(NewBooks::first_check_after() < NewBooks::check_every());
}
