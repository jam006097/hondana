#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod support;

use hondana_application::{RepositoryError, StoreRead};
use hondana_domain::{Grouping, Store, StoreItemId, ViewQuery};
use support::{count, empty_shelf, holding, shelf_with};

#[test]
fn reading_a_list_saves_the_books_of_the_store_and_counts_them() {
    let (mut shelf, _) = empty_shelf();
    let book = vec![holding(Store::Kindle, "B1", "本")];
    let read = shelf.read_store_list(Store::Kindle, book).unwrap();
    assert!(matches!(read, StoreRead::Replaced { count: 1, .. }));
    assert_eq!(count(&shelf, Store::Kindle), 1);
}

#[test]
fn reading_a_store_keeps_other_stores() {
    let kobo = vec![holding(Store::Kobo, "k1", "楽天")];
    let (mut shelf, _) = shelf_with(Store::Kobo, kobo);
    let kindle = vec![holding(Store::Kindle, "B1", "アマゾン")];
    shelf.read_store_list(Store::Kindle, kindle).unwrap();
    let both = (count(&shelf, Store::Kindle), count(&shelf, Store::Kobo));
    assert_eq!(both, (1, 1));
}

#[test]
fn a_list_that_cannot_be_saved_is_reported() {
    let (mut shelf, faults) = empty_shelf();
    faults.save.set(true);
    let book = vec![holding(Store::Kindle, "B1", "本")];
    let result = shelf.read_store_list(Store::Kindle, book);
    assert_eq!(result.unwrap_err().to_string(), "書き込めません");
}

#[test]
fn view_returns_filtered_entries() {
    let books = vec![
        holding(Store::Kindle, "B1", "A"),
        holding(Store::Kindle, "B2", "B"),
    ];
    let (shelf, _) = shelf_with(Store::Kindle, books);
    let query = ViewQuery {
        search: "b".to_owned(),
        ..ViewQuery::default()
    };
    assert_eq!(shelf.view_shelf(&query).unwrap().len(), 1);
}

#[test]
fn view_of_empty_shelf_is_empty() {
    let (shelf, _) = empty_shelf();
    assert_eq!(shelf.view_shelf(&ViewQuery::default()).unwrap().len(), 0);
}

fn two_volumes() -> hondana_application::Bookshelf {
    let volumes = vec![
        holding(Store::Kindle, "B1", "架空の冒険 1"),
        holding(Store::Kindle, "B2", "架空の冒険 2"),
    ];
    shelf_with(Store::Kindle, volumes).0
}

#[test]
fn the_shelf_can_be_viewed_in_groups() {
    let shelf = two_volumes();
    let query = ViewQuery::default();
    let groups = |grouping| shelf.view_groups(&query, grouping).unwrap().len();
    assert_eq!(groups(Grouping::Series), 1);
    assert_eq!(groups(Grouping::Separate), 2);
}

#[test]
fn a_search_looks_at_single_books_whatever_the_grouping() {
    let shelf = two_volumes();
    let count = |search: &str| {
        let query = ViewQuery {
            search: search.to_owned(),
            ..ViewQuery::default()
        };
        shelf.view_groups(&query, Grouping::Series).unwrap().len()
    };
    assert_eq!(count("冒険"), 2);
    assert_eq!(count(" 　"), 1);
}

#[test]
fn opening_a_book_is_remembered() {
    let books = vec![
        holding(Store::Honto, "1", "あ"),
        holding(Store::Honto, "2", "い"),
    ];
    let (mut shelf, _) = shelf_with(Store::Honto, books);
    let second = StoreItemId::parse("2").unwrap();
    assert_eq!(shelf.record_opening(Store::Honto, &second), Ok(true));
    let first = shelf.view_shelf(&ViewQuery::default()).unwrap();
    assert_eq!(first[0].title().as_str(), "い");
    assert_eq!(shelf.record_opening(Store::Kobo, &second), Ok(false));
}

#[test]
fn a_shelf_that_cannot_be_read_is_never_replaced() {
    let book = holding(Store::Kindle, "B1", "本");
    let (mut shelf, faults) = shelf_with(Store::Kindle, vec![book.clone()]);
    let before = shelf.library();
    faults.load.set(true);
    let failed = Err(RepositoryError::new("読めません"));
    let id = book.item_id().clone();
    let other = vec![holding(Store::Kindle, "B2", "別")];
    let read = shelf.read_store_list(Store::Kindle, other);
    assert_eq!(read.map(|_| ()), failed.clone());
    let opened = shelf.record_opening(Store::Kindle, &id);
    assert_eq!(opened.map(|_| ()), failed);
    faults.load.set(false);
    assert_eq!(shelf.library(), before);
}

#[test]
fn a_change_that_cannot_be_saved_is_reported() {
    let book = holding(Store::Kindle, "B1", "本");
    let (mut shelf, faults) = shelf_with(Store::Kindle, vec![book.clone()]);
    faults.save.set(true);
    let failed = RepositoryError::new("書き込めません");
    let opened = shelf.record_opening(Store::Kindle, book.item_id());
    assert_eq!(opened, Err(failed));
}

#[test]
fn a_reading_tells_the_books_it_added() {
    let old = holding(Store::Kobo, "k1", "既刊");
    let (mut shelf, _) = shelf_with(Store::Kobo, vec![old.clone()]);
    let fresh = vec![old, holding(Store::Kobo, "k2", "新刊")];
    let read = shelf.read_store_list(Store::Kobo, fresh).unwrap();
    let StoreRead::Replaced { count, arrivals } = read else {
        panic!("{read:?}");
    };
    assert_eq!(count, 2);
    let ids: Vec<&str> = arrivals.iter().map(StoreItemId::as_str).collect();
    assert_eq!(ids, ["k2"]);
}

fn two_kindle_books() -> hondana_application::Bookshelf {
    let books = vec![
        holding(Store::Kindle, "B1", "A"),
        holding(Store::Kindle, "B2", "B"),
    ];
    shelf_with(Store::Kindle, books).0
}

#[test]
fn a_store_list_with_no_books_keeps_the_books_of_that_store() {
    let mut shelf = two_kindle_books();
    let read = shelf.read_store_list(Store::Kindle, vec![]).unwrap();
    assert_eq!(read, StoreRead::KeptOnEmptyList);
    assert_eq!(count(&shelf, Store::Kindle), 2);
}

#[test]
fn a_store_list_with_books_replaces_that_store() {
    let mut shelf = two_kindle_books();
    let one = vec![holding(Store::Kindle, "B3", "C")];
    let read = shelf.read_store_list(Store::Kindle, one).unwrap();
    assert!(matches!(read, StoreRead::Replaced { count: 1, .. }));
    assert_eq!(count(&shelf, Store::Kindle), 1);
}

#[test]
fn an_empty_list_for_a_store_without_books_is_read_as_none() {
    let mut shelf = two_kindle_books();
    let read = shelf.read_store_list(Store::Kobo, vec![]).unwrap();
    let none = StoreRead::Replaced {
        count: 0,
        arrivals: vec![],
    };
    assert_eq!(read, none);
}

#[test]
fn the_keeping_choice_and_the_remembered_view_come_back_as_given() {
    let (mut shelf, _) = empty_shelf();
    assert!(!shelf.keeps());
    shelf.set_keeping(true).unwrap();
    assert!(shelf.keeps());
    assert_eq!(shelf.remembered_view(), None);
    shelf.remember_view("series,recent").unwrap();
    assert_eq!(shelf.remembered_view().as_deref(), Some("series,recent"));
    assert!(!shelf.set_aside_unreadable());
}
