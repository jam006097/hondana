#![allow(clippy::unwrap_used)]

use hondana_adapters::presenter::{StoreWindow, card_model, counts_text};
use hondana_domain::{Holding, Library, Store, ViewQuery};
use hondana_testkit::{kindle, kobo, shelf};

fn book(store: Store, percent: Option<u8>) -> Holding {
    let builder = match store {
        Store::Kindle => kindle("B1", "テストの架空読本")
            .cover("https://m.media-amazon.com/c.jpg"),
        Store::Kobo => kobo("x", "テストの架空読本")
            .cover("https://thumbnail.image.rakuten.co.jp/c.jpg"),
        Store::Honto => hondana_testkit::honto("1", "テストの架空読本"),
    };
    let builder = builder.authors(&["Kasora Name", "山田 太郎"]);
    percent
        .map_or(builder.clone(), |p| builder.percent(p))
        .build()
        .unwrap()
}

#[test]
fn card_model_lists_one_link_per_store() {
    let mut library = Library::default();
    library.replace_store(Store::Kindle, vec![book(Store::Kindle, Some(42))]);
    library.replace_store(Store::Kobo, vec![book(Store::Kobo, None)]);
    let entry = library.view(&ViewQuery::default()).remove(0);
    let card = card_model(&entry);
    assert_eq!(card.title, "テストの架空読本");
    assert_eq!(card.authors, "Kasora Name、山田 太郎");
    assert_eq!(
        card.cover_src.as_deref(),
        Some("https://m.media-amazon.com/c.jpg")
    );
    let labels: Vec<&str> =
        card.links.iter().map(|l| l.label.as_str()).collect();
    let title = "テストの架空読本";
    let opens = [
        format!("{title}をKindleで開く（42%）"),
        format!("{title}を楽天Koboで開く"),
    ];
    assert_eq!(labels, opens);
    assert_eq!(
        card.links[1].href,
        "https://books.rakuten.co.jp/e-book/kobo/library/"
    );
    assert_eq!(card.links[0].css_class, "badge kindle");
}

#[test]
fn counts_text_shows_each_store_and_shown_total() {
    let mut library = Library::default();
    library.replace_store(
        Store::Kindle,
        ["B1", "B2"]
            .map(|id| kindle(id, id).build().unwrap())
            .to_vec(),
    );
    library.replace_store(Store::Kobo, vec![kobo("k1", "k1").build().unwrap()]);
    assert_eq!(
        counts_text(&library, 3),
        "Kindle 2冊・楽天Kobo 1冊・表示 3冊"
    );
}

fn shelf_items(
    grouping: hondana_domain::Grouping,
) -> Vec<hondana_adapters::presenter::ShelfItemModel> {
    use hondana_adapters::presenter::shelf_item_model;
    use hondana_domain::group_entries;
    let mut library = Library::default();
    let volume =
        |id: &str, title: &str| kindle(id, title).authors(&["山田", "佐藤"]);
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

fn bundle_in(
    items: &[hondana_adapters::presenter::ShelfItemModel],
) -> &hondana_adapters::presenter::BundleModel {
    use hondana_adapters::presenter::ShelfItemModel;
    items
        .iter()
        .find_map(|item| match item {
            ShelfItemModel::Bundle(bundle) => Some(bundle),
            ShelfItemModel::Book(_) => None,
        })
        .unwrap()
}

#[test]
fn a_series_shows_its_name_count_authors_and_covers() {
    use hondana_adapters::presenter::ShelfItemModel;
    let items = shelf_items(hondana_domain::Grouping::Series);
    let ShelfItemModel::Book(card) = &items[0] else {
        panic!("先頭は1冊の本");
    };
    assert_eq!(card.title, "別の本");
    let bundle = bundle_in(&items);
    assert_eq!(bundle.name, "架空の冒険");
    assert_eq!(bundle.summary, "2冊・山田、佐藤");
    assert_eq!(bundle.count_label, "2冊");
    assert_eq!(bundle.authors, "山田、佐藤");
    assert_eq!(bundle.covers, ["https://m.media-amazon.com/1.jpg"]);
    assert_eq!(bundle.cards.len(), 2);
    assert_eq!(
        bundle.spoken,
        "架空の冒険、2冊・山田、佐藤。シリーズの本を見る"
    );
}

#[test]
fn an_author_group_shows_the_author_once() {
    let items = shelf_items(hondana_domain::Grouping::Author);
    let bundle = bundle_in(&items);
    assert_eq!(bundle.name, "山田");
    assert_eq!(bundle.summary, "2冊");
}

#[test]
fn a_series_without_authors_shows_only_the_count() {
    let library =
        shelf([kindle("B1", "架空の冒険 1"), kindle("B2", "架空の冒険 2")])
            .unwrap();
    let items = items_by(&library, hondana_domain::Grouping::Series);
    assert_eq!(bundle_in(&items).summary, "2冊");
}

#[test]
fn the_shown_count_is_books_not_groups() {
    use hondana_adapters::presenter::shown_books;
    assert_eq!(
        shown_books(&shelf_items(hondana_domain::Grouping::Series)),
        3
    );
    assert_eq!(
        shown_books(&shelf_items(hondana_domain::Grouping::Separate)),
        3
    );
}

#[test]
fn a_bundle_stacks_at_most_three_covers_from_the_front() {
    let cover = |n: u8| format!("https://m.media-amazon.com/{n}.jpg");
    let volumes = (1..=5).map(|n| {
        kindle(&format!("B{n}"), &format!("架空の冒険 {n}")).cover(&cover(n))
    });
    let library = shelf(volumes).unwrap();
    let items = items_by(&library, hondana_domain::Grouping::Series);
    assert_eq!(bundle_in(&items).covers, [1, 2, 3].map(cover));
}

#[test]
fn an_opened_bundle_is_found_again_by_its_key() {
    use hondana_adapters::presenter::find_bundle;
    let items = shelf_items(hondana_domain::Grouping::Series);
    let bundle = bundle_in(&items);
    assert_eq!(find_bundle(&items, &bundle.key), Some(bundle));
    assert_eq!(find_bundle(&items, "架空の冒険"), None);
}

#[test]
fn series_with_the_same_name_by_different_authors_have_different_keys() {
    use hondana_adapters::presenter::ShelfItemModel;
    let volume = |id: &str, n: u8, author: &str| {
        kindle(id, &format!("架空の冒険 {n}")).authors(&[author])
    };
    let library = shelf([
        volume("B1", 1, "山田"),
        volume("B2", 2, "山田"),
        volume("B3", 1, "佐藤"),
        volume("B4", 2, "佐藤"),
    ])
    .unwrap();
    let items = items_by(&library, hondana_domain::Grouping::Series);
    let keys: std::collections::BTreeSet<&str> = items
        .iter()
        .filter_map(|item| match item {
            ShelfItemModel::Bundle(bundle) => Some(bundle.key.as_str()),
            ShelfItemModel::Book(_) => None,
        })
        .collect();
    assert_eq!(keys.len(), 2);
}

#[test]
fn a_card_shows_reading_progress_and_which_book_each_link_opens() {
    let mut library = Library::default();
    library.replace_store(
        Store::Kindle,
        vec![kindle("B1", "本").percent(42).build().unwrap()],
    );
    library
        .replace_store(Store::Kobo, vec![kobo("abc", "本").build().unwrap()]);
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

fn store_labels(
    library: &hondana_domain::Library,
) -> Vec<(String, Vec<String>)> {
    use hondana_adapters::presenter::{ShelfItemModel, shelf_item_model};
    use hondana_domain::{Grouping, ViewQuery, group_entries};
    group_entries(library.view(&ViewQuery::default()), Grouping::Series)
        .iter()
        .filter_map(|group| match shelf_item_model(group) {
            ShelfItemModel::Bundle(series) => Some(series),
            ShelfItemModel::Book(_) => None,
        })
        .map(|series| {
            (
                series.count_label,
                series.stores.into_iter().map(|s| s.label).collect(),
            )
        })
        .collect()
}

#[test]
fn a_series_shows_how_many_books_each_store_has() {
    let kindles = [
        kindle("B1", "架空の冒険 1").authors(&["山田"]),
        kindle("B2", "架空の冒険 2").authors(&["山田"]),
    ];
    let kobo = kobo("k2", "架空の冒険（２）").authors(&["山田"]);
    let mut library = shelf(kindles.into_iter().chain([kobo])).unwrap();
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
    let kindles = ["B1", "B2", "B3"].map(|id| kindle(id, id));
    let kobos = ["k1", "k2"].map(|id| kobo(id, id));
    let library = shelf(kindles.into_iter().chain(kobos)).unwrap();
    let chips = store_filters(&library);
    let shown: Vec<(&str, &str, Option<Store>)> = chips
        .iter()
        .map(|c| (c.value, c.label.as_str(), c.store))
        .collect();
    assert_eq!(
        shown,
        [
            ("all", "すべて", None),
            ("kindle", "Kindle 3", Some(Store::Kindle)),
            ("kobo", "楽天Kobo 2", Some(Store::Kobo)),
        ],
        "本の無いストアは出さない"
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
        ("架空の本をhontoで開く", "honto", "badge honto")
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
    library.replace_store(
        Store::Honto,
        vec![hondana_testkit::honto("1", "本").build().unwrap()],
    );
    library.replace_store(
        Store::Kindle,
        vec![kindle("B1", "本").build().unwrap()],
    );
    assert_eq!(counts_text(&library, 2), "Kindle 1冊・honto 1冊・表示 2冊");
}

#[test]
fn a_series_tile_says_which_volumes_are_missing() {
    use hondana_adapters::presenter::missing_volumes_text;
    assert_eq!(missing_volumes_text(&[]), None);
    assert_eq!(
        missing_volumes_text(&[3]),
        Some(String::from("3巻が抜けています"))
    );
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
    let series = items_by(&library, hondana_domain::Grouping::Series);
    let author = items_by(&library, hondana_domain::Grouping::Author);
    let missing = |items: &[ShelfItemModel]| match items.first() {
        Some(ShelfItemModel::Bundle(bundle)) => bundle.missing.clone(),
        _ => None,
    };
    assert_eq!(missing(&series), Some(String::from("3巻が抜けています")));
    assert_eq!(missing(&author), None);
}

fn items_by(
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
    let opened = (0..12_u32)
        .map(|n| kindle(&format!("B{n:09}"), &format!("本{n:02}")).recent(n));
    let unplaced = kindle("B999999999", "位置の無い本");
    let library = shelf(opened.chain([unplaced])).unwrap();
    let row: Vec<String> = recent_row(&library.view(&ViewQuery::default()))
        .into_iter()
        .map(|card| card.title)
        .collect();
    assert_eq!(RECENT_ROW_LIMIT, 8);
    let first_eight: Vec<String> =
        (0..8).map(|n| format!("本{n:02}")).collect();
    assert_eq!(row, first_eight);
}

#[test]
fn a_shelf_saved_before_the_recent_order_has_no_recent_row() {
    use hondana_adapters::presenter::recent_row;
    let old = shelf([kindle("B1", "前の版の本")]).unwrap();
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
fn samples_are_offered_and_counted_only_when_there_are_any() {
    use hondana_adapters::presenter::samples_toggle_label;
    let bought = kobo("a", "本");
    let without = shelf([bought.clone()]).unwrap();
    assert_eq!(samples_toggle_label(&without), None);
    let library = shelf([bought, kobo("s", "見本").sample()]).unwrap();
    let label = samples_toggle_label(&library);
    assert_eq!(label.as_deref(), Some("サンプルも表示 1"));
    assert_eq!(
        counts_text(&library, 1),
        "楽天Kobo 1冊・サンプル 1冊・表示 1冊"
    );
}

#[test]
fn a_shown_sample_is_marked() {
    let books = [kobo("a", "本"), kobo("s", "見本").sample()];
    let query = ViewQuery {
        show_samples: true,
        ..ViewQuery::default()
    };
    let marks: Vec<(String, Option<&str>)> = shelf(books)
        .unwrap()
        .view(&query)
        .iter()
        .map(card_model)
        .map(|card| (card.title, card.sample_mark))
        .collect();
    let expected = [
        ("本".to_owned(), None),
        ("見本".to_owned(), Some("サンプル")),
    ];
    assert_eq!(marks, expected);
}

#[test]
fn a_sample_without_authors_is_spoken_by_title_and_store() {
    let library = shelf([kobo("x", "架空の試し読み").sample()]).unwrap();
    let query = ViewQuery {
        show_samples: true,
        ..ViewQuery::default()
    };
    let entry = library.view(&query).remove(0);
    let card = card_model(&entry);
    assert_eq!(card.spoken, "架空の試し読み、サンプル。楽天Koboで開く");
}

#[test]
fn a_card_is_spoken_with_its_authors_and_progress() {
    let mut library = Library::default();
    library.replace_store(Store::Kindle, vec![book(Store::Kindle, Some(42))]);
    let entry = library.view(&ViewQuery::default()).remove(0);
    assert_eq!(
        card_model(&entry).spoken,
        "テストの架空読本、Kasora Name、山田 太郎、42%まで読んだ。Kindleで開く"
    );
}

#[test]
fn a_series_with_gaps_says_which_volumes_are_missing() {
    let library = shelf(["1", "2", "4"].map(|n| {
        kindle(&format!("B{n}"), &format!("架空の冒険 {n}")).authors(&["山田"])
    }))
    .unwrap();
    let items = items_by(&library, hondana_domain::Grouping::Series);
    let spoken = &bundle_in(&items).spoken;
    assert!(spoken.contains("3巻が抜けています"), "{spoken}");
}

#[test]
fn arrivals_are_shown_in_the_order_they_came() {
    use hondana_adapters::presenter::arrivals;
    use hondana_domain::StoreItemId;
    let library = shelf([
        kindle("B1", "架空の本"),
        kindle("B2", "架空の新刊"),
        kindle("B3", "架空の続刊"),
    ])
    .unwrap();
    let entries = library.view(&ViewQuery::default());
    let came = ["B3", "B2", "B9"]
        .map(|id| (Store::Kindle, StoreItemId::parse(id).unwrap()));
    let shown = arrivals(&entries, &came).unwrap();
    let titles: Vec<&str> =
        shown.cards.iter().map(|c| c.title.as_str()).collect();
    assert_eq!(titles, ["架空の続刊", "架空の新刊"]);
    assert_eq!(shown.heading, "新しく入った本（2冊）");
    assert_eq!(arrivals(&entries, &[]), None);
}

#[test]
fn many_arrivals_show_the_first_eight_and_count_them_all() {
    use hondana_adapters::presenter::arrivals;
    use hondana_domain::StoreItemId;
    let ids: Vec<String> = (10..22).map(|n| format!("B{n}")).collect();
    let library =
        shelf(ids.iter().map(|id| kindle(id, &format!("架空の本{id}"))))
            .unwrap();
    let entries = library.view(&ViewQuery::default());
    let came: Vec<(Store, StoreItemId)> = ids
        .iter()
        .map(|id| (Store::Kindle, StoreItemId::parse(id).unwrap()))
        .collect();
    let shown = arrivals(&entries, &came).unwrap();
    assert_eq!(shown.cards.len(), 8);
    assert_eq!(shown.heading, "新しく入った本（12冊）");
}

fn trip(n: u32) -> hondana_testkit::HoldingBuilder {
    kindle(&format!("B{n}"), &format!("架空の旅 {n}")).authors(&["山田"])
}

#[test]
fn a_series_offers_the_volume_after_the_last_opened_one() {
    let library = shelf([trip(1).recent(0), trip(2)]).unwrap();
    let items = items_by(&library, hondana_domain::Grouping::Series);
    let next = bundle_in(&items).next.clone().unwrap();
    assert_eq!(next.label, "2巻を開く");
    assert_eq!(next.spoken, "架空の旅の2巻を開く");
    assert_eq!(next.link.item_id, "B2");
}

#[test]
fn a_series_read_partway_offers_to_go_on() {
    let library = shelf([trip(1).recent(0).percent(30), trip(2)]).unwrap();
    let items = items_by(&library, hondana_domain::Grouping::Series);
    let next = bundle_in(&items).next.clone().unwrap();
    assert_eq!(next.label, "1巻の続きを開く");
    assert_eq!(next.link.item_id, "B1");
}

#[test]
fn only_series_offer_a_next_volume() {
    let library = shelf([trip(1).recent(0), trip(2)]).unwrap();
    let items = items_by(&library, hondana_domain::Grouping::Author);
    assert_eq!(bundle_in(&items).next, None);
    let none_opened = shelf([trip(1), trip(2)]).unwrap();
    let unopened = items_by(&none_opened, hondana_domain::Grouping::Series);
    assert_eq!(bundle_in(&unopened).next, None);
}

#[test]
fn a_chosen_store_whose_chip_is_gone_falls_back_to_all_stores() {
    use hondana_adapters::presenter::{store_choice_in, store_filters};
    let library = shelf([kindle("B1", "本")]).unwrap();
    let chips = store_filters(&library);
    assert_eq!(store_choice_in(Some(Store::Kobo), &chips), None);
    assert_eq!(
        store_choice_in(Some(Store::Kindle), &chips),
        Some(Store::Kindle)
    );
    assert_eq!(store_choice_in(None, &chips), None);
}
