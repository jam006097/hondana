#![allow(clippy::unwrap_used)]

use hondana_application::{
    LibraryRepository, RepositoryError, clear_library, import_holdings, view_groups, view_shelf,
};
use hondana_domain::{Grouping, Holding, Library, Store, ViewQuery};
use hondana_testkit::{kindle, kobo};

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
    let count = import_holdings(&mut repo, Store::Kindle, vec![holding(Store::Kindle, "B1", "本")]).unwrap();
    assert_eq!(count, 1);
    assert_eq!(repo.saved.unwrap().count(Store::Kindle), 1);
}

#[test]
fn import_keeps_other_stores() {
    let mut repo = FakeRepository::default();
    import_holdings(&mut repo, Store::Kobo, vec![holding(Store::Kobo, "k1", "楽天")]).unwrap();
    import_holdings(&mut repo, Store::Kindle, vec![holding(Store::Kindle, "B1", "アマゾン")]).unwrap();
    let saved = repo.saved.unwrap();
    assert_eq!((saved.count(Store::Kindle), saved.count(Store::Kobo)), (1, 1));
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
        vec![holding(Store::Kindle, "B1", "A"), holding(Store::Kindle, "B2", "B")],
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
fn clear_removes_everything() {
    let mut repo = FakeRepository::default();
    import_holdings(&mut repo, Store::Kindle, vec![holding(Store::Kindle, "B1", "A")]).unwrap();
    clear_library(&mut repo).unwrap();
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
    assert_eq!(view_groups(&repo, &query, Grouping::Series).unwrap().len(), 1);
    assert_eq!(view_groups(&repo, &query, Grouping::Separate).unwrap().len(), 2);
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
fn a_quiet_reading_reports_what_would_change_without_saving() {
    use hondana_application::preview_import;
    use hondana_domain::StoreChange;
    let mut repo = FakeRepository::default();
    import_holdings(&mut repo, Store::Kobo, vec![holding(Store::Kobo, "k1", "既刊")]).unwrap();
    let before = repo.saved.clone();
    let fresh = vec![holding(Store::Kobo, "k1", "既刊"), holding(Store::Kobo, "k2", "新刊")];
    assert_eq!(
        preview_import(&repo, Store::Kobo, &fresh).unwrap(),
        StoreChange { added: 1, gone: 0 }
    );
    assert_eq!(repo.saved, before);
}
