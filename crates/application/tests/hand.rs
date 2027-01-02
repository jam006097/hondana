#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod support;

use hondana_application::{Bookshelf, RepositoryError};
use hondana_domain::{Grouping, Placement, Store, StoreItemId, ViewQuery};
use support::{Faults, holding, shelf_with};

fn two_volumes() -> (Bookshelf, Faults) {
    let volumes = vec![
        holding(Store::Kindle, "B000000001", "架空の冒険 1"),
        holding(Store::Kindle, "B000000002", "架空の冒険 2"),
    ];
    shelf_with(Store::Kindle, volumes)
}

fn second() -> (Store, StoreItemId) {
    (Store::Kindle, StoreItemId::parse("B000000002").unwrap())
}

fn take_out_second(shelf: &mut Bookshelf) {
    shelf
        .change_hand(|hand, entries| {
            assert_eq!(entries.len(), 2);
            hand.place([second()], &Placement::Alone);
        })
        .unwrap();
}

fn series_count(shelf: &Bookshelf) -> usize {
    let query = ViewQuery::default();
    shelf.view_groups(&query, Grouping::Series).unwrap().len()
}

#[test]
fn a_hand_change_sees_the_whole_shelf_and_is_saved() {
    let (mut shelf, _) = two_volumes();
    assert_eq!(series_count(&shelf), 1);
    take_out_second(&mut shelf);
    assert!(shelf.has_hand_changes());
    assert_eq!(series_count(&shelf), 2);
}

#[test]
fn a_hand_change_that_cannot_be_saved_is_reported() {
    let (mut shelf, faults) = two_volumes();
    faults.hand_save.set(true);
    let result = shelf.change_hand(|hand, _| {
        hand.place([second()], &Placement::Alone);
    });
    assert_eq!(result, Err(RepositoryError::new("書き込めません")));
    assert_eq!(series_count(&shelf), 1);
}

#[test]
fn forgetting_the_hand_changes_brings_the_series_back() {
    let (mut shelf, _) = two_volumes();
    take_out_second(&mut shelf);
    shelf.forget_hand().unwrap();
    assert!(!shelf.has_hand_changes());
    assert_eq!(series_count(&shelf), 1);
}

#[test]
fn clearing_the_shelf_forgets_the_books_and_the_hand_changes() {
    let (mut shelf, _) = two_volumes();
    take_out_second(&mut shelf);
    shelf.clear().unwrap();
    assert_eq!(shelf.library().stores(), []);
    assert!(!shelf.has_hand_changes());
}
