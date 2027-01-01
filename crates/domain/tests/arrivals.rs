#![allow(clippy::unwrap_used)]

use hondana_domain::{Holding, Library, Store, StoreItemId};
use hondana_testkit::{kindle, kobo};

fn library_of(store: Store, holdings: Vec<Holding>) -> Library {
    let mut library = Library::default();
    library.replace_store(store, holdings);
    library
}

fn ids(items: &[StoreItemId]) -> Vec<&str> {
    items.iter().map(StoreItemId::as_str).collect()
}

#[test]
fn books_that_were_not_there_before_are_arrivals() {
    let library = library_of(
        Store::Kindle,
        vec![kindle("B1", "架空の本").build().unwrap()],
    );
    let fresh = [
        kindle("B2", "架空の新刊").build().unwrap(),
        kindle("B1", "架空の本").build().unwrap(),
        kindle("B3", "架空の続刊").build().unwrap(),
    ];
    let arrived = library.arrivals(Store::Kindle, &fresh);
    assert_eq!(ids(&arrived), ["B2", "B3"]);
}

#[test]
fn the_first_read_of_a_store_brings_no_arrivals() {
    let library = library_of(
        Store::Kobo,
        vec![kobo("k1", "架空の漫画").build().unwrap()],
    );
    let fresh = [kindle("B1", "架空の本").build().unwrap()];
    assert_eq!(library.arrivals(Store::Kindle, &fresh), []);
}

#[test]
fn samples_are_not_arrivals_but_buying_one_is() {
    let library = library_of(
        Store::Kobo,
        vec![
            kobo("a", "架空の本").build().unwrap(),
            kobo("s", "架空の見本").sample().build().unwrap(),
        ],
    );
    let fresh = [
        kobo("a", "架空の本").build().unwrap(),
        kobo("s", "架空の見本").build().unwrap(),
        kobo("t", "別の架空の見本").sample().build().unwrap(),
    ];
    assert_eq!(ids(&library.arrivals(Store::Kobo, &fresh)), ["s"]);
}

#[test]
fn a_book_of_another_store_in_the_list_is_no_arrival() {
    let library = library_of(
        Store::Kindle,
        vec![kindle("B1", "架空の本").build().unwrap()],
    );
    let fresh = [kobo("k9", "架空の別の本").build().unwrap()];
    assert_eq!(library.arrivals(Store::Kindle, &fresh), []);
}
