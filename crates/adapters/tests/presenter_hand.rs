#![allow(clippy::unwrap_used)]

use hondana_adapters::presenter::{
    BundleModel, ShelfItemModel, card_books, edit_grouping_label, join_choices,
    pick_label, shelf_item_model, split_name,
};
use hondana_domain::{
    Grouping, HandGrouping, Library, Placement, Store, StoreItemId, ViewQuery,
    group_entries_by_hand,
};
use hondana_testkit::{kindle, kobo, shelf, trip_volume as trip};

fn items(library: &Library, hand: &HandGrouping) -> Vec<ShelfItemModel> {
    let entries = library.view(&ViewQuery::default());
    group_entries_by_hand(entries, Grouping::Series, hand)
        .iter()
        .map(shelf_item_model)
        .collect()
}

fn bundles(items: &[ShelfItemModel]) -> Vec<&BundleModel> {
    items
        .iter()
        .filter_map(|item| match item {
            ShelfItemModel::Bundle(bundle) => Some(bundle),
            ShelfItemModel::Book(_) => None,
        })
        .collect()
}

fn taken(id: &str) -> (Store, StoreItemId) {
    (Store::Kindle, StoreItemId::parse(id).unwrap())
}

#[test]
fn a_series_shows_whether_its_grouping_was_changed_by_hand() {
    let library = shelf([trip(1), trip(2), trip(3)]).unwrap();
    let before = items(&library, &HandGrouping::default());
    assert!(!bundles(&before)[0].by_hand);
    let mut hand = HandGrouping::default();
    hand.place([taken("B3")], &Placement::Alone);
    let after = items(&library, &hand);
    assert!(bundles(&after)[0].by_hand);
}

#[test]
fn a_card_names_the_store_books_it_stands_for() {
    let library =
        shelf([trip(1), kobo("k1", "架空の旅 1").authors(&["山田"])]).unwrap();
    let card = hondana_adapters::presenter::card_model(
        &library.view(&ViewQuery::default())[0],
    );
    let kobo_id = (Store::Kobo, StoreItemId::parse("k1").unwrap());
    assert_eq!(card_books(&card), [taken("B1"), kobo_id]);
}

#[test]
fn a_split_off_series_gets_a_name_no_other_series_has() {
    let library = shelf([trip(1), trip(2)]).unwrap();
    let mut hand = HandGrouping::default();
    let first = split_name(&items(&library, &hand), "架空の旅");
    assert_eq!(first, "架空の旅（その2）");
    let books = [taken("B1"), taken("B2")];
    hand.place(books, &Placement::Into(first));
    let second = split_name(&items(&library, &hand), "架空の旅");
    assert_eq!(second, "架空の旅（その3）");
}

#[test]
fn the_books_to_put_in_are_every_other_book_and_series() {
    let library = shelf([
        trip(1),
        trip(2),
        kindle("C1", "架空の庭").authors(&["佐藤"]),
        kindle("D1", "架空の海 1").authors(&["鈴木"]),
        kindle("D2", "架空の海 2").authors(&["鈴木"]),
    ])
    .unwrap();
    let list = items(&library, &HandGrouping::default());
    let key = bundles(&list)
        .into_iter()
        .find(|b| b.name == "架空の旅")
        .unwrap()
        .key
        .clone();
    let labels: Vec<String> = join_choices(&list, &key)
        .into_iter()
        .map(|choice| choice.label)
        .collect();
    assert_eq!(labels.len(), 2);
    assert!(labels.contains(&String::from("架空の庭")));
    assert!(labels.contains(&String::from("架空の海（2冊）")));
}

#[test]
fn a_chosen_entry_brings_all_of_its_store_books() {
    let library = shelf([
        trip(1),
        trip(2),
        kindle("D1", "架空の海 1").authors(&["鈴木"]),
        kindle("D2", "架空の海 2").authors(&["鈴木"]),
    ])
    .unwrap();
    let list = items(&library, &HandGrouping::default());
    let key = bundles(&list)
        .into_iter()
        .find(|b| b.name == "架空の旅")
        .unwrap()
        .key
        .clone();
    let choice = join_choices(&list, &key).remove(0);
    assert_eq!(choice.books, [taken("D1"), taken("D2")]);
    assert_eq!(choice.value, "kindle:D1");
}

#[test]
fn the_edit_words_name_the_book_and_the_state() {
    assert_eq!(pick_label("架空の旅 1"), "架空の旅 1を選ぶ");
    assert_eq!(edit_grouping_label(false), "まとめ方を直す");
    assert_eq!(edit_grouping_label(true), "直し終わる");
}

#[test]
fn the_gaps_button_counts_the_series_with_missing_volumes() {
    use hondana_adapters::presenter::gaps_toggle_label;
    assert_eq!(gaps_toggle_label(0), None);
    assert_eq!(
        gaps_toggle_label(3).as_deref(),
        Some("抜けている巻があるシリーズ（3）")
    );
}

#[test]
fn a_new_series_is_named_after_a_picked_series_or_the_first_book() {
    use hondana_adapters::presenter::{series_name_for, shelf_choices};
    let library = shelf([
        kindle("C1", "架空の庭").authors(&["佐藤"]),
        trip(1),
        trip(2),
    ])
    .unwrap();
    let choices = shelf_choices(&items(&library, &HandGrouping::default()));
    let labels: Vec<&str> =
        choices.iter().map(|choice| choice.label.as_str()).collect();
    assert_eq!(labels, ["架空の庭", "架空の旅（2冊）"]);
    assert_eq!(series_name_for(&choices), "架空の旅");
    assert_eq!(series_name_for(&choices[..1]), "架空の庭");
    assert_eq!(series_name_for(&[]), "");
}

#[test]
fn a_typed_series_name_is_trimmed_and_may_not_be_blank() {
    use hondana_adapters::presenter::series_name_from;
    assert_eq!(
        series_name_from("  架空の短編 ").as_deref(),
        Some("架空の短編")
    );
    assert_eq!(series_name_from("\u{3000} "), None);
}
