#![allow(clippy::unwrap_used)]

use hondana_application::{
    LibraryRepository, Login, RefreshReport, RefreshStep, RepositoryError,
    StoreReply, import_holdings, plan_refresh, refresh_store,
};
use hondana_domain::{Holding, Library, Store, StoreChange};
use hondana_testkit::kindle;

#[derive(Default)]
struct FakeRepository {
    saved: Option<Library>,
    fail_on_save: bool,
}

impl LibraryRepository for FakeRepository {
    fn load(&self) -> Result<Library, RepositoryError> {
        Ok(self.saved.clone().unwrap_or_default())
    }

    fn save(&mut self, library: &Library) -> Result<(), RepositoryError> {
        if self.fail_on_save {
            return Err(RepositoryError::new("書き込めません"));
        }
        self.saved = Some(library.clone());
        Ok(())
    }
}

fn book(id: &str) -> Holding {
    kindle(id, &format!("架空の本{id}")).build().unwrap()
}

fn one_kindle_book() -> FakeRepository {
    let mut repo = FakeRepository::default();
    import_holdings(&mut repo, Store::Kindle, vec![book("B000000001")])
        .unwrap();
    repo
}

fn count(repo: &FakeRepository) -> usize {
    repo.load().unwrap().count(Store::Kindle)
}

#[test]
fn every_store_on_the_shelf_is_read_whatever_its_login() {
    let plan = plan_refresh(&[Store::Kobo], |_| Login::SignedOut);
    assert_eq!(plan.read, [Store::Kobo]);
    assert_eq!(plan.unsure, []);
}

#[test]
fn a_signed_in_store_with_no_books_is_read_too() {
    let plan = plan_refresh(&[Store::Kobo], |store| match store {
        Store::Kindle => Login::SignedIn,
        Store::Kobo | Store::Honto => Login::SignedOut,
    });
    assert_eq!(plan.read, [Store::Kindle, Store::Kobo]);
}

#[test]
fn a_store_with_no_books_whose_login_is_unsure_is_named_not_read() {
    let plan = plan_refresh(&[Store::Honto], |store| match store {
        Store::Kindle | Store::Kobo => Login::Unsure,
        Store::Honto => Login::SignedOut,
    });
    assert_eq!(plan.read, [Store::Honto]);
    assert_eq!(plan.unsure, [Store::Kindle, Store::Kobo]);
}

#[test]
fn a_signed_out_store_with_no_books_is_left_out() {
    let plan = plan_refresh(&[], |_| Login::SignedOut);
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
    for shelf in shelves() {
        for a in logins {
            for b in logins {
                for c in logins {
                    let states = [a, b, c];
                    let login = |store: Store| {
                        let at = Store::ALL.iter().position(|s| *s == store);
                        states[at.unwrap_or_default()]
                    };
                    let plan = plan_refresh(&shelf, login);
                    let mut planned: Vec<Store> =
                        [plan.read, plan.unsure, plan.left_out].concat();
                    planned.sort_unstable();
                    assert_eq!(planned, Store::ALL, "{shelf:?} {states:?}");
                }
            }
        }
    }
}

#[test]
fn a_fresh_list_replaces_the_store_and_tells_what_came() {
    let mut repo = one_kindle_book();
    let fresh = vec![book("B000000001"), book("B000000009")];
    let step =
        refresh_store(&mut repo, Store::Kindle, Ok(StoreReply::Listed(fresh)));
    let RefreshStep::Updated { change, arrivals } = step else {
        panic!("{step:?}");
    };
    assert_eq!(change, StoreChange { added: 1, gone: 0 });
    assert_eq!(arrivals.len(), 1);
    assert_eq!(count(&repo), 2);
}

#[test]
fn an_empty_list_keeps_the_books_whether_or_not_the_store_had_any() {
    let mut repo = one_kindle_book();
    let kept = Ok(StoreReply::Listed(vec![]));
    assert_eq!(
        refresh_store(&mut repo, Store::Kindle, kept.clone()),
        RefreshStep::NothingReadable
    );
    assert_eq!(
        refresh_store(&mut repo, Store::Kobo, kept),
        RefreshStep::NothingReadable
    );
    assert_eq!(count(&repo), 1);
}

#[test]
fn an_unreadable_reply_keeps_the_books() {
    let mut repo = one_kindle_book();
    let step =
        refresh_store(&mut repo, Store::Kindle, Ok(StoreReply::Unreadable));
    assert_eq!(step, RefreshStep::NothingReadable);
    assert_eq!(count(&repo), 1);
}

#[test]
fn a_reply_in_a_new_shape_fails_by_its_reason() {
    let mut repo = one_kindle_book();
    let broken = Ok(StoreReply::Broken(String::from("形が違います")));
    let step = refresh_store(&mut repo, Store::Kindle, broken);
    assert_eq!(step, RefreshStep::Failed(String::from("形が違います")));
    assert_eq!(count(&repo), 1);
}

#[test]
fn an_emptied_shelf_takes_nothing_back() {
    let mut repo = FakeRepository::default();
    for reply in [
        StoreReply::Listed(vec![book("B000000001")]),
        StoreReply::Unreadable,
        StoreReply::Broken(String::from("形が違います")),
    ] {
        let step = refresh_store(&mut repo, Store::Kindle, Ok(reply));
        assert_eq!(step, RefreshStep::ShelfCleared);
    }
    assert_eq!(count(&repo), 0);
}

#[test]
fn a_store_that_did_not_answer_fails_even_on_an_emptied_shelf() {
    let mut repo = FakeRepository::default();
    let silent = Err(String::from("ログインしてください"));
    let step = refresh_store(&mut repo, Store::Kindle, silent);
    assert_eq!(
        step,
        RefreshStep::Failed(String::from("ログインしてください"))
    );
}

#[test]
fn a_list_that_cannot_be_saved_fails() {
    let mut repo = one_kindle_book();
    repo.fail_on_save = true;
    let fresh = Ok(StoreReply::Listed(vec![book("B000000009")]));
    let step = refresh_store(&mut repo, Store::Kindle, fresh);
    assert_eq!(step, RefreshStep::Failed(String::from("書き込めません")));
}

#[test]
fn a_report_gathers_each_step_in_order_and_stops_on_an_emptied_shelf() {
    let plan = plan_refresh(&[Store::Kindle], |store| match store {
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
