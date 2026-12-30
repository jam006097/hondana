#![allow(clippy::unwrap_used)]

use hondana_application::{LibraryRepository, RepositoryError, clear_library, import_holdings, view_shelf};
use hondana_domain::{Holding, HttpsUrl, Library, Store, StoreItemId, Title, ViewQuery};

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
    Holding {
        store,
        item_id: StoreItemId::parse(id).unwrap(),
        title: Title::parse(title).unwrap(),
        authors: vec![],
        cover_url: None,
        percent_read: None,
        open_url: HttpsUrl::parse("https://example.com/x").unwrap(),
    }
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
