#![allow(clippy::unwrap_used)]

use hondana_adapters::presenter::{StoreWindow, card_model, counts_text};
use hondana_domain::{Holding, Library, Store, ViewQuery};
use hondana_testkit::{kindle, kobo};

fn book(store: Store, percent: Option<u8>) -> Holding {
    let builder = match store {
        Store::Kindle => kindle("B1", "テストの架空読本").cover("https://m.media-amazon.com/c.jpg"),
        Store::Kobo => kobo("x", "テストの架空読本").cover("https://thumbnail.image.rakuten.co.jp/c.jpg"),
        Store::Honto => hondana_testkit::honto("1", "テストの架空読本"),
    };
    let builder = builder.authors(&["Kai Bell", "和田 卓人"]);
    percent.map_or(builder.clone(), |p| builder.percent(p)).build().unwrap()
}

#[test]
fn card_model_lists_one_link_per_store() {
    let mut library = Library::default();
    library.replace_store(Store::Kindle, vec![book(Store::Kindle, Some(42))]);
    library.replace_store(Store::Kobo, vec![book(Store::Kobo, None)]);
    let entry = library.view(&ViewQuery::default()).remove(0);
    let card = card_model(&entry);
    assert_eq!(card.title, "テストの架空読本");
    assert_eq!(card.authors, "Kai Bell、和田 卓人");
    assert_eq!(card.cover_src.as_deref(), Some("https://m.media-amazon.com/c.jpg"));
    let labels: Vec<&str> = card.links.iter().map(|l| l.label.as_str()).collect();
    assert_eq!(labels, vec!["Kindleで開く（42%）", "楽天Koboで開く"]);
    assert_eq!(card.links[1].href, "https://books.rakuten.co.jp/e-book/kobo/library/");
    assert_eq!(card.links[0].css_class, "badge kindle");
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
fn a_card_shows_reading_progress_and_which_book_each_link_opens() {
    let mut library = Library::default();
    library.replace_store(Store::Kindle, vec![kindle("B1", "本").percent(42).build().unwrap()]);
    library.replace_store(Store::Kobo, vec![kobo("abc", "本").build().unwrap()]);
    let card = card_model(&library.view(&ViewQuery::default())[0]);
    assert_eq!(card.progress.as_deref(), Some("42%"));
    let opens: Vec<(Store, &str)> = card
        .links
        .iter()
        .map(|link| (link.store, link.item_id.as_str()))
        .collect();
    assert_eq!(opens, [(Store::Kindle, "B1"), (Store::Kobo, "abc")]);
    assert_eq!(card.sample_mark, None);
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
    assert_eq!((link.store, link.item_id.as_str()), (Store::Honto, "123"));
    assert_eq!(store_from_value("honto"), Some(Store::Honto));
    assert_eq!(
        StoreWindow::opening_book(Store::Honto),
        "hontoで本を開いています。準備に数秒かかることがあります…"
    );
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
fn samples_are_marked_counted_and_offered_only_when_there_are_any() {
    use hondana_adapters::presenter::samples_toggle_label;
    let mut library = Library::default();
    library.replace_store(Store::Kobo, vec![kobo("a", "本").build().unwrap()]);
    assert_eq!(samples_toggle_label(&library), None);
    library.replace_store(
        Store::Kobo,
        vec![
            kobo("a", "本").build().unwrap(),
            kobo("s", "見本").sample().build().unwrap(),
        ],
    );
    assert_eq!(samples_toggle_label(&library).as_deref(), Some("サンプルも表示 1"));
    assert_eq!(counts_text(&library, 1), "楽天Kobo 1冊・サンプル 1冊・表示 1冊");
    let query = ViewQuery {
        show_samples: true,
        ..ViewQuery::default()
    };
    let marked: Vec<(String, Option<&str>)> = library
        .view(&query)
        .iter()
        .map(card_model)
        .map(|card| (card.title, card.sample_mark))
        .collect();
    assert_eq!(marked, [("本".to_owned(), None), ("見本".to_owned(), Some("サンプル"))]);
}
