use std::cell::Cell;
use std::rc::Rc;

use hondana_application::{
    Bookshelf, HandRepository, LibraryRepository, RepositoryError, ShelfStorage,
};
use hondana_domain::{HandGrouping, Holding, Library, Store};
use hondana_testkit::{honto, kindle, kobo};

#[derive(Clone, Default)]
pub struct Faults {
    pub load: Rc<Cell<bool>>,
    pub save: Rc<Cell<bool>>,
    pub hand_save: Rc<Cell<bool>>,
}

#[derive(Default)]
struct FakeStorage {
    library: Library,
    hand: HandGrouping,
    keeping: bool,
    view: Option<String>,
    faults: Faults,
}

fn refused(fault: &Rc<Cell<bool>>, why: &str) -> Result<(), RepositoryError> {
    if fault.get() {
        Err(RepositoryError::new(why))
    } else {
        Ok(())
    }
}

impl LibraryRepository for FakeStorage {
    fn load(&self) -> Result<Library, RepositoryError> {
        refused(&self.faults.load, "読めません")?;
        Ok(self.library.clone())
    }

    fn save(&mut self, library: &Library) -> Result<(), RepositoryError> {
        refused(&self.faults.save, "書き込めません")?;
        self.library = library.clone();
        Ok(())
    }
}

impl HandRepository for FakeStorage {
    fn load_hand(&self) -> Result<HandGrouping, RepositoryError> {
        Ok(self.hand.clone())
    }

    fn save_hand(
        &mut self,
        hand: &HandGrouping,
    ) -> Result<(), RepositoryError> {
        refused(&self.faults.hand_save, "書き込めません")?;
        self.hand = hand.clone();
        Ok(())
    }
}

impl ShelfStorage for FakeStorage {
    fn keeps(&self) -> bool {
        self.keeping
    }

    fn set_keeping(&mut self, on: bool) -> Result<(), RepositoryError> {
        refused(&self.faults.save, "書き込めません")?;
        self.keeping = on;
        Ok(())
    }

    fn set_aside_unreadable(&self) -> bool {
        false
    }

    fn remembered_view(&self) -> Option<String> {
        self.view.clone()
    }

    fn remember_view(&mut self, choices: &str) -> Result<(), RepositoryError> {
        self.view = Some(choices.to_owned());
        Ok(())
    }
}

pub fn empty_shelf() -> (Bookshelf, Faults) {
    let storage = FakeStorage::default();
    let faults = storage.faults.clone();
    (Bookshelf::new(storage), faults)
}

pub fn holding(store: Store, id: &str, title: &str) -> Holding {
    match store {
        Store::Kindle => kindle(id, title),
        Store::Kobo => kobo(id, title),
        Store::Honto => honto(id, title),
    }
    .build()
    .unwrap()
}

pub fn shelf_with(store: Store, books: Vec<Holding>) -> (Bookshelf, Faults) {
    let (mut shelf, faults) = empty_shelf();
    shelf.read_store_list(store, books).unwrap();
    (shelf, faults)
}

pub fn count(shelf: &Bookshelf, store: Store) -> usize {
    shelf.library().count(store)
}
