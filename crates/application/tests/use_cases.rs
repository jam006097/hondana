#![allow(clippy::unwrap_used)]

use hondana_application::{
    LibraryRepository, RepositoryError, StoreRead, import_holdings,
    read_store_list, view_groups, view_shelf,
};
use hondana_domain::{Grouping, Holding, Library, Store, ViewQuery};
use hondana_testkit::{kindle, kobo};

#[derive(Default)]
struct FakeRepository {
    saved: Option<Library>,
    fail_on_save: bool,
    fail_on_load: bool,
}

impl LibraryRepository for FakeRepository {
    fn load(&self) -> Result<Library, RepositoryError> {
        if self.fail_on_load {
            return Err(RepositoryError::new("読めません"));
        }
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

fn holding(store: Store, id: &str, title: &str) -> Holding {
    match store {
        Store::Kindle => kindle(id, title),
        Store::Kobo => kobo(id, title),
        Store::Honto => hondana_testkit::honto(id, title),
    }
    .build()
    .unwrap()
}

#[test]
fn import_saves_holdings_for_the_store_and_reports_count() {
    let mut repo = FakeRepository::default();
    let count = import_holdings(
        &mut repo,
        Store::Kindle,
        vec![holding(Store::Kindle, "B1", "本")],
    )
    .unwrap();
    assert_eq!(count, 1);
    assert_eq!(repo.saved.unwrap().count(Store::Kindle), 1);
}

#[test]
fn import_keeps_other_stores() {
    let mut repo = FakeRepository::default();
    import_holdings(
        &mut repo,
        Store::Kobo,
        vec![holding(Store::Kobo, "k1", "楽天")],
    )
    .unwrap();
    import_holdings(
        &mut repo,
        Store::Kindle,
        vec![holding(Store::Kindle, "B1", "アマゾン")],
    )
    .unwrap();
    let saved = repo.saved.unwrap();
    assert_eq!(
        (saved.count(Store::Kindle), saved.count(Store::Kobo)),
        (1, 1)
    );
}

#[test]
fn import_reports_repository_failure() {
    let mut repo = FakeRepository {
        fail_on_save: true,
        ..FakeRepository::default()
    };
    let result = import_holdings(&mut repo, Store::Kindle, vec![]);
    assert_eq!(result.unwrap_err().to_string(), "書き込めません");
}

#[test]
fn view_returns_filtered_entries() {
    let mut repo = FakeRepository::default();
    import_holdings(
        &mut repo,
        Store::Kindle,
        vec![
            holding(Store::Kindle, "B1", "A"),
            holding(Store::Kindle, "B2", "B"),
        ],
    )
    .unwrap();
    let query = ViewQuery {
        search: "b".to_owned(),
        ..ViewQuery::default()
    };
    let shelf = view_shelf(&repo, &query).unwrap();
    assert_eq!(shelf.len(), 1);
}

#[test]
fn view_of_empty_repository_is_empty() {
    let repo = FakeRepository::default();
    assert_eq!(view_shelf(&repo, &ViewQuery::default()).unwrap().len(), 0);
}

#[test]
fn the_shelf_can_be_viewed_in_groups() {
    let mut repo = FakeRepository::default();
    let volumes = vec![
        holding(Store::Kindle, "B1", "架空の冒険 1"),
        holding(Store::Kindle, "B2", "架空の冒険 2"),
    ];
    import_holdings(&mut repo, Store::Kindle, volumes).unwrap();
    let query = ViewQuery::default();
    assert_eq!(
        view_groups(&repo, &query, Grouping::Series).unwrap().len(),
        1
    );
    assert_eq!(
        view_groups(&repo, &query, Grouping::Separate)
            .unwrap()
            .len(),
        2
    );
}

#[test]
fn a_search_looks_at_single_books_whatever_the_grouping() {
    let mut repo = FakeRepository::default();
    let volumes = vec![
        holding(Store::Kindle, "B1", "架空の冒険 1"),
        holding(Store::Kindle, "B2", "架空の冒険 2"),
    ];
    import_holdings(&mut repo, Store::Kindle, volumes).unwrap();
    let count = |search: &str| {
        let query = ViewQuery {
            search: search.to_owned(),
            ..ViewQuery::default()
        };
        view_groups(&repo, &query, Grouping::Series).unwrap().len()
    };
    assert_eq!(count("冒険"), 2);
    assert_eq!(count(" 　"), 1);
}

#[test]
fn opening_a_book_is_remembered() {
    use hondana_application::record_opening;
    use hondana_domain::StoreItemId;
    let mut repo = FakeRepository::default();
    let books = vec![
        holding(Store::Honto, "1", "あ"),
        holding(Store::Honto, "2", "い"),
    ];
    import_holdings(&mut repo, Store::Honto, books).unwrap();
    let second = StoreItemId::parse("2").unwrap();
    assert_eq!(record_opening(&mut repo, Store::Honto, &second), Ok(true));
    assert_eq!(
        view_shelf(&repo, &ViewQuery::default()).unwrap()[0]
            .title()
            .as_str(),
        "い"
    );
    assert_eq!(record_opening(&mut repo, Store::Kobo, &second), Ok(false));
}

fn one_book() -> (FakeRepository, Holding) {
    let mut repo = FakeRepository::default();
    let book = holding(Store::Kindle, "B1", "本");
    import_holdings(&mut repo, Store::Kindle, vec![book.clone()]).unwrap();
    (repo, book)
}

#[test]
fn a_shelf_that_cannot_be_read_is_never_replaced() {
    use hondana_application::record_opening;
    let (mut repo, book) = one_book();
    repo.fail_on_load = true;
    let (store, id) = (Store::Kindle, book.item_id().clone());
    let before = repo.saved.clone();
    let failed = Err(RepositoryError::new("読めません"));
    let books = vec![book.clone()];
    assert_eq!(import_holdings(&mut repo, store, books), failed.clone());
    let opened = record_opening(&mut repo, store, &id);
    assert_eq!(opened.map(usize::from), failed);
    assert_eq!(repo.saved, before);
}

#[test]
fn a_change_that_cannot_be_saved_is_reported() {
    use hondana_application::record_opening;
    let (mut repo, book) = one_book();
    repo.fail_on_save = true;
    let (store, id) = (Store::Kindle, book.item_id().clone());
    let failed = RepositoryError::new("書き込めません");
    assert_eq!(record_opening(&mut repo, store, &id), Err(failed));
}

#[test]
fn a_reading_tells_the_books_it_added() {
    let mut repo = FakeRepository::default();
    let old = holding(Store::Kobo, "k1", "既刊");
    import_holdings(&mut repo, Store::Kobo, vec![old.clone()]).unwrap();
    let fresh = vec![old, holding(Store::Kobo, "k2", "新刊")];
    let read = read_store_list(&mut repo, Store::Kobo, fresh).unwrap();
    let StoreRead::Replaced { count, arrivals } = read else {
        panic!("{read:?}");
    };
    assert_eq!(count, 2);
    let ids: Vec<&str> = arrivals
        .iter()
        .map(hondana_domain::StoreItemId::as_str)
        .collect();
    assert_eq!(ids, ["k2"]);
}

fn two_kindle_books() -> FakeRepository {
    let mut repo = FakeRepository::default();
    let books = vec![
        holding(Store::Kindle, "B1", "A"),
        holding(Store::Kindle, "B2", "B"),
    ];
    import_holdings(&mut repo, Store::Kindle, books).unwrap();
    repo
}

#[test]
fn a_store_list_with_no_books_keeps_the_books_of_that_store() {
    let mut repo = two_kindle_books();
    let read = read_store_list(&mut repo, Store::Kindle, vec![]).unwrap();
    assert_eq!(read, StoreRead::KeptOnEmptyList);
    assert_eq!(repo.load().unwrap().count(Store::Kindle), 2);
}

#[test]
fn a_store_list_with_books_replaces_that_store() {
    let mut repo = two_kindle_books();
    let one = vec![holding(Store::Kindle, "B3", "C")];
    let read = read_store_list(&mut repo, Store::Kindle, one).unwrap();
    assert!(matches!(read, StoreRead::Replaced { count: 1, .. }));
    assert_eq!(repo.load().unwrap().count(Store::Kindle), 1);
}

#[test]
fn an_empty_list_for_a_store_without_books_is_read_as_none() {
    let mut repo = two_kindle_books();
    let read = read_store_list(&mut repo, Store::Kobo, vec![]).unwrap();
    let none = StoreRead::Replaced {
        count: 0,
        arrivals: vec![],
    };
    assert_eq!(read, none);
}
