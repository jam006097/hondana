#![allow(clippy::unwrap_used)]

#[allow(dead_code)]
mod support;

use hondana_application::{
    Bookshelf, Login, RefreshReport, RefreshStep, StoreReply,
};
use hondana_domain::{Holding, Store, StoreChange};
use support::{count, empty_shelf, holding, shelf_with};

fn book(id: &str) -> Holding {
    holding(Store::Kindle, id, &format!("架空の本{id}"))
}

fn one_kindle_book() -> (Bookshelf, support::Faults) {
    shelf_with(Store::Kindle, vec![book("B000000001")])
}

fn shelf_of(stores: &[Store]) -> Bookshelf {
    let (mut shelf, _) = empty_shelf();
    for store in stores {
        let one = vec![holding(*store, "1", "架空の本")];
        shelf.read_store_list(*store, one).unwrap();
    }
    shelf
}

#[test]
fn every_store_on_the_shelf_is_read_whatever_its_login() {
    let plan = shelf_of(&[Store::Kobo]).plan_refresh(|_| Login::SignedOut);
    assert_eq!(plan.read, [Store::Kobo]);
    assert_eq!(plan.unsure, []);
}

#[test]
fn a_signed_in_store_with_no_books_is_read_too() {
    let plan = shelf_of(&[Store::Kobo]).plan_refresh(|store| match store {
        Store::Kindle => Login::SignedIn,
        Store::Kobo | Store::Honto => Login::SignedOut,
    });
    assert_eq!(plan.read, [Store::Kindle, Store::Kobo]);
}

#[test]
fn a_store_with_no_books_whose_login_is_unsure_is_named_not_read() {
    let plan = shelf_of(&[Store::Honto]).plan_refresh(|store| match store {
        Store::Kindle | Store::Kobo => Login::Unsure,
        Store::Honto => Login::SignedOut,
    });
    assert_eq!(plan.read, [Store::Honto]);
    assert_eq!(plan.unsure, [Store::Kindle, Store::Kobo]);
}

#[test]
fn a_signed_out_store_with_no_books_is_left_out() {
    let plan = shelf_of(&[]).plan_refresh(|_| Login::SignedOut);
    assert_eq!(plan.read, []);
    assert_eq!(plan.unsure, []);
    assert_eq!(plan.left_out, Store::ALL);
}

fn shelves() -> Vec<Vec<Store>> {
    (0_u8..8)
        .map(|mask| {
            Store::ALL
                .into_iter()
                .zip([1_u8, 2, 4])
                .filter(|(_, bit)| mask & bit != 0)
                .map(|(store, _)| store)
                .collect()
        })
        .collect()
}

#[test]
fn every_store_is_planned_exactly_once_whatever_the_state() {
    let logins = [Login::SignedIn, Login::Unsure, Login::SignedOut];
    for stores in shelves() {
        let shelf = shelf_of(&stores);
        for a in logins {
            for b in logins {
                for c in logins {
                    let states = [a, b, c];
                    let login = |store: Store| {
                        let at = Store::ALL.iter().position(|s| *s == store);
                        states[at.unwrap_or_default()]
                    };
                    let plan = shelf.plan_refresh(login);
                    let mut planned: Vec<Store> =
                        [plan.read, plan.unsure, plan.left_out].concat();
                    planned.sort_unstable();
                    assert_eq!(planned, Store::ALL, "{stores:?} {states:?}");
                }
            }
        }
    }
}

#[test]
fn a_fresh_list_replaces_the_store_and_tells_what_came() {
    let (mut shelf, _) = one_kindle_book();
    let fresh = vec![book("B000000001"), book("B000000009")];
    let step =
        shelf.refresh_store(Store::Kindle, Ok(StoreReply::Listed(fresh)));
    let RefreshStep::Updated { change, arrivals } = step else {
        panic!("{step:?}");
    };
    assert_eq!(change, StoreChange { added: 1, gone: 0 });
    assert_eq!(arrivals.len(), 1);
    assert_eq!(count(&shelf, Store::Kindle), 2);
}

#[test]
fn an_empty_list_keeps_the_books_whether_or_not_the_store_had_any() {
    let (mut shelf, _) = one_kindle_book();
    let kept = Ok(StoreReply::Listed(vec![]));
    assert_eq!(
        shelf.refresh_store(Store::Kindle, kept.clone()),
        RefreshStep::NothingReadable
    );
    assert_eq!(
        shelf.refresh_store(Store::Kobo, kept),
        RefreshStep::NothingReadable
    );
    assert_eq!(count(&shelf, Store::Kindle), 1);
}

#[test]
fn an_unreadable_reply_keeps_the_books() {
    let (mut shelf, _) = one_kindle_book();
    let step = shelf.refresh_store(Store::Kindle, Ok(StoreReply::Unreadable));
    assert_eq!(step, RefreshStep::NothingReadable);
    assert_eq!(count(&shelf, Store::Kindle), 1);
}

#[test]
fn a_reply_in_a_new_shape_fails_by_its_reason() {
    let (mut shelf, _) = one_kindle_book();
    let broken = Ok(StoreReply::Broken(String::from("形が違います")));
    let step = shelf.refresh_store(Store::Kindle, broken);
    assert_eq!(step, RefreshStep::Failed(String::from("形が違います")));
    assert_eq!(count(&shelf, Store::Kindle), 1);
}

#[test]
fn an_emptied_shelf_takes_nothing_back() {
    let (mut shelf, _) = empty_shelf();
    for reply in [
        StoreReply::Listed(vec![book("B000000001")]),
        StoreReply::Unreadable,
        StoreReply::Broken(String::from("形が違います")),
    ] {
        let step = shelf.refresh_store(Store::Kindle, Ok(reply));
        assert_eq!(step, RefreshStep::ShelfCleared);
    }
    assert_eq!(count(&shelf, Store::Kindle), 0);
}

#[test]
fn a_store_that_did_not_answer_fails_even_on_an_emptied_shelf() {
    let (mut shelf, _) = empty_shelf();
    let silent = Err(String::from("ログインしてください"));
    let step = shelf.refresh_store(Store::Kindle, silent);
    assert_eq!(
        step,
        RefreshStep::Failed(String::from("ログインしてください"))
    );
}

#[test]
fn a_list_that_cannot_be_saved_fails() {
    let (mut shelf, faults) = one_kindle_book();
    faults.save.set(true);
    let fresh = Ok(StoreReply::Listed(vec![book("B000000009")]));
    let step = shelf.refresh_store(Store::Kindle, fresh);
    assert_eq!(step, RefreshStep::Failed(String::from("書き込めません")));
}

#[test]
fn a_report_gathers_each_step_in_order_and_stops_on_an_emptied_shelf() {
    let plan = shelf_of(&[Store::Kindle]).plan_refresh(|store| match store {
        Store::Kobo => Login::Unsure,
        Store::Kindle | Store::Honto => Login::SignedIn,
    });
    let mut report = RefreshReport::planned(&plan);
    let added = StoreChange { added: 1, gone: 0 };
    let updated = RefreshStep::Updated {
        change: added,
        arrivals: vec![],
    };
    assert!(report.record(Store::Kindle, updated));
    assert!(report.record(Store::Honto, RefreshStep::NothingReadable));
    let failed = RefreshStep::Failed(String::from("だめ"));
    assert!(report.record(Store::Kobo, failed));
    assert!(!report.record(Store::Kindle, RefreshStep::ShelfCleared));
    assert_eq!(report.changes, [(Store::Kindle, added)]);
    assert_eq!(report.kept, [Store::Honto]);
    assert_eq!(report.unsure, [Store::Kobo]);
    assert_eq!(report.failed, [(Store::Kobo, String::from("だめ"))]);
}
