#![allow(clippy::unwrap_used)]

use hondana_domain::{
    Grouping, HandGrouping, Placement, ShelfGroup, Store, StoreItemId,
    ViewQuery, group_entries_by_hand,
};
use hondana_testkit::{HoldingBuilder, kindle, kobo, shelf};

fn id(text: &str) -> (Store, StoreItemId) {
    (Store::Kindle, StoreItemId::parse(text).unwrap())
}

fn groups(
    books: impl IntoIterator<Item = HoldingBuilder>,
    hand: &HandGrouping,
) -> Vec<(String, Vec<String>, bool)> {
    let library = shelf(books).unwrap();
    let entries = library.view(&ViewQuery::default());
    group_entries_by_hand(entries, Grouping::Series, hand)
        .into_iter()
        .map(|group| match group {
            ShelfGroup::Single(entry) => (
                String::from("-"),
                vec![entry.title().as_str().to_owned()],
                false,
            ),
            ShelfGroup::Series(bundle) | ShelfGroup::Author(bundle) => {
                let titles = bundle
                    .entries()
                    .iter()
                    .map(|e| e.title().as_str().to_owned())
                    .collect();
                (bundle.name().to_owned(), titles, bundle.by_hand())
            }
        })
        .collect()
}

fn trip(n: u32) -> HoldingBuilder {
    kindle(&format!("B{n}"), &format!("架空の旅 {n}")).authors(&["山田"])
}

#[test]
fn with_no_hand_changes_the_series_are_as_before() {
    let found = groups([trip(1), trip(2)], &HandGrouping::default());
    let titles = vec![String::from("架空の旅 1"), String::from("架空の旅 2")];
    assert_eq!(found, [(String::from("架空の旅"), titles, false)]);
}

#[test]
fn a_book_taken_out_of_a_series_stands_alone() {
    let mut hand = HandGrouping::default();
    hand.place([id("B3")], &Placement::Alone);
    let found = groups([trip(1), trip(2), trip(3)], &hand);
    assert_eq!(found.len(), 2);
    assert!(found.contains(&(
        String::from("-"),
        vec![String::from("架空の旅 3")],
        false
    )));
    assert!(found.iter().any(|(_, _, by_hand)| *by_hand));
}

#[test]
fn books_put_into_a_series_join_it_whoever_wrote_them() {
    let mut hand = HandGrouping::default();
    hand.place([id("C1")], &Placement::Into(String::from("架空の旅")));
    let other = kindle("C1", "架空の旅路 外伝").authors(&["佐藤"]);
    let found = groups([trip(1), trip(2), other], &hand);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].1.len(), 3);
    assert!(found[0].2);
}

#[test]
fn two_single_books_can_be_put_together() {
    let mut hand = HandGrouping::default();
    let name = String::from("架空の短編");
    hand.place([id("D1"), id("D2")], &Placement::Into(name.clone()));
    let books = [
        kindle("D1", "架空の朝").authors(&["佐藤"]),
        kindle("D2", "架空の夜").authors(&["鈴木"]),
    ];
    let found = groups(books, &hand);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].0, name);
}

#[test]
fn undoing_puts_the_books_back_as_they_were() {
    let mut hand = HandGrouping::default();
    hand.place([id("B2")], &Placement::Alone);
    hand.forget([id("B2")]);
    assert!(hand.is_empty());
    assert_eq!(groups([trip(1), trip(2)], &hand).len(), 1);
}

#[test]
fn a_book_is_found_by_any_of_its_stores() {
    let mut hand = HandGrouping::default();
    let kobo_id = (Store::Kobo, StoreItemId::parse("k2").unwrap());
    hand.place([kobo_id], &Placement::Alone);
    let both = [
        trip(1),
        trip(2),
        kobo("k2", "架空の旅 2").authors(&["山田"]),
    ];
    let found = groups(both, &hand);
    assert_eq!(found.len(), 2);
}

#[test]
fn placing_a_book_again_replaces_the_first_placement() {
    let mut hand = HandGrouping::default();
    hand.place([id("B2")], &Placement::Alone);
    hand.place([id("B2")], &Placement::Into(String::from("架空の旅")));
    assert_eq!(
        hand.placements().collect::<Vec<_>>(),
        [(&id("B2"), &Placement::Into(String::from("架空の旅")))]
    );
}

#[test]
fn hand_changes_do_not_touch_author_groups() {
    let mut hand = HandGrouping::default();
    hand.place([id("B2")], &Placement::Alone);
    let library = shelf([trip(1), trip(2)]).unwrap();
    let entries = library.view(&ViewQuery::default());
    let by_author = group_entries_by_hand(entries, Grouping::Author, &hand);
    assert_eq!(by_author.len(), 1);
}

fn undone(
    books: Vec<HoldingBuilder>,
    hand: &mut HandGrouping,
    name: &str,
) -> usize {
    let library = shelf(books).unwrap();
    hand.undo(name, &library.view(&ViewQuery::default()));
    hand.len()
}

#[test]
fn undoing_a_series_brings_back_the_books_taken_out_of_it() {
    let mut hand = HandGrouping::default();
    hand.place([id("B2")], &Placement::Alone);
    hand.place(
        [id("B3")],
        &Placement::Into(String::from("架空の旅（その2）")),
    );
    hand.place([id("E1")], &Placement::Alone);
    let books = vec![trip(1), trip(2), trip(3), kindle("E1", "架空の別の本")];
    assert_eq!(undone(books, &mut hand, "架空の旅"), 1);
}

#[test]
fn undoing_a_series_forgets_the_books_put_into_it() {
    let mut hand = HandGrouping::default();
    hand.place([id("C1")], &Placement::Into(String::from("架空の旅")));
    hand.place([id("E1")], &Placement::Alone);
    let books = vec![
        trip(1),
        kindle("C1", "架空の外伝"),
        kindle("E1", "架空の本"),
    ];
    assert_eq!(undone(books, &mut hand, "架空の旅"), 1);
}

#[test]
fn a_book_put_in_joins_the_series_even_when_it_comes_first() {
    let mut hand = HandGrouping::default();
    hand.place([id("C1")], &Placement::Into(String::from("架空の旅")));
    let first = kindle("C1", "架空の外伝").authors(&["佐藤"]).recent(0);
    let found = groups([first, trip(1), trip(2)], &hand);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].1.len(), 3);
}

#[test]
fn a_series_made_by_hand_keeps_its_place_on_the_shelf() {
    let mut hand = HandGrouping::default();
    let name = String::from("架空の短編");
    hand.place([id("D1"), id("D2")], &Placement::Into(name.clone()));
    let books = [
        kindle("D1", "架空の朝").authors(&["佐藤"]).recent(0),
        kindle("D2", "架空の夜").authors(&["鈴木"]).recent(3),
        kindle("E1", "架空の昼").authors(&["田中"]).recent(1),
    ];
    let found = groups(books, &hand);
    assert_eq!(found[0].0, name);
}

#[test]
fn every_placed_store_book_is_counted() {
    let mut hand = HandGrouping::default();
    assert!(hand.is_empty());
    hand.place([id("B1"), id("B2")], &Placement::Alone);
    assert!(!hand.is_empty());
    assert_eq!(hand.len(), 2);
}
