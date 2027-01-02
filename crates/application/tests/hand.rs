#![allow(clippy::unwrap_used)]

use hondana_application::{
    HandRepository, LibraryRepository, RepositoryError, change_hand,
    clear_shelf, forget_hand, has_hand_changes, import_holdings,
    view_groups_with_hand,
};
use hondana_domain::{
    Grouping, HandGrouping, Library, Placement, Store, StoreItemId, ViewQuery,
};
use hondana_testkit::kindle;

#[derive(Default)]
struct FakeRepository {
    library: Library,
    hand: HandGrouping,
    hand_saves: usize,
    fail_on_hand_save: bool,
}

impl LibraryRepository for FakeRepository {
    fn load(&self) -> Result<Library, RepositoryError> {
        Ok(self.library.clone())
    }

    fn save(&mut self, library: &Library) -> Result<(), RepositoryError> {
        self.library = library.clone();
        Ok(())
    }
}

impl HandRepository for FakeRepository {
    fn load_hand(&self) -> Result<HandGrouping, RepositoryError> {
        Ok(self.hand.clone())
    }

    fn save_hand(
        &mut self,
        hand: &HandGrouping,
    ) -> Result<(), RepositoryError> {
        if self.fail_on_hand_save {
            return Err(RepositoryError::new("書き込めません"));
        }
        self.hand = hand.clone();
        self.hand_saves = self.hand_saves.saturating_add(1);
        Ok(())
    }
}

fn two_volumes() -> FakeRepository {
    let mut repo = FakeRepository::default();
    let volumes = vec![
        kindle("B000000001", "架空の冒険 1").build().unwrap(),
        kindle("B000000002", "架空の冒険 2").build().unwrap(),
    ];
    import_holdings(&mut repo, Store::Kindle, volumes).unwrap();
    repo
}

fn second() -> (Store, StoreItemId) {
    (Store::Kindle, StoreItemId::parse("B000000002").unwrap())
}

fn take_out_second(repo: &mut FakeRepository) {
    change_hand(repo, |hand, entries| {
        assert_eq!(entries.len(), 2);
        hand.place([second()], &Placement::Alone);
    })
    .unwrap();
}

fn series_count(repo: &FakeRepository) -> usize {
    let query = ViewQuery::default();
    view_groups_with_hand(repo, &query, Grouping::Series)
        .unwrap()
        .len()
}

#[test]
fn a_hand_change_sees_the_whole_shelf_and_is_saved() {
    let mut repo = two_volumes();
    assert_eq!(series_count(&repo), 1);
    take_out_second(&mut repo);
    assert_eq!(repo.hand_saves, 1);
    assert!(has_hand_changes(&repo));
    assert_eq!(series_count(&repo), 2);
}

#[test]
fn a_hand_change_that_cannot_be_saved_is_reported() {
    let mut repo = two_volumes();
    repo.fail_on_hand_save = true;
    let result = change_hand(&mut repo, |hand, _| {
        hand.place([second()], &Placement::Alone);
    });
    assert_eq!(result, Err(RepositoryError::new("書き込めません")));
}

#[test]
fn forgetting_the_hand_changes_brings_the_series_back() {
    let mut repo = two_volumes();
    take_out_second(&mut repo);
    forget_hand(&mut repo).unwrap();
    assert!(!has_hand_changes(&repo));
    assert_eq!(series_count(&repo), 1);
}

#[test]
fn clearing_the_shelf_forgets_the_books_and_the_hand_changes() {
    let mut repo = two_volumes();
    take_out_second(&mut repo);
    clear_shelf(&mut repo).unwrap();
    assert_eq!(repo.load().unwrap().stores(), []);
    assert!(!has_hand_changes(&repo));
}
