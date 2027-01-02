use hondana_adapters::presenter::Words;
use hondana_adapters::{
    InMemoryRepository, PERSIST_OFF, PERSIST_ON, hand_from_json, hand_to_json,
    library_from_json, library_to_json, persists_by_choice,
};
use hondana_application::{
    Bookshelf, HandRepository, LibraryRepository, RepositoryError, ShelfStorage,
};
use hondana_domain::{HandGrouping, Library};
use web_sys::Storage;

const LIBRARY_KEY: &str = "hondana.library.v1";
const PERSIST_KEY: &str = "hondana.persist";
const VIEW_KEY: &str = "hondana.view.v1";
const HAND_KEY: &str = "hondana.grouping.v1";
const UNREADABLE_KEY: &str = "hondana.library.unreadable";

fn device_storage() -> Option<Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

fn read(key: &str) -> Option<String> {
    device_storage()?.get_item(key).ok().flatten()
}

fn on_storage<E>(
    work: impl FnOnce(&Storage) -> Result<(), E>,
) -> Result<(), RepositoryError> {
    device_storage()
        .and_then(|storage| work(&storage).ok())
        .ok_or_else(|| RepositoryError::new(Words::SAVE_FAILED))
}

fn write(key: &str, value: &str) -> Result<(), RepositoryError> {
    on_storage(|storage| storage.set_item(key, value))
}

fn forget(key: &str) -> Result<(), RepositoryError> {
    on_storage(|storage| storage.remove_item(key))
}

fn forget_on_device() -> Result<(), RepositoryError> {
    forget(LIBRARY_KEY)?;
    forget(VIEW_KEY)?;
    forget(HAND_KEY)?;
    forget(UNREADABLE_KEY)?;
    write(PERSIST_KEY, PERSIST_OFF)
}

#[derive(Debug)]
struct BrowserRepository {
    memory: InMemoryRepository,
    hand: HandGrouping,
    persist: bool,
    kept_unreadable: bool,
}

fn keep_aside(json: &str) -> bool {
    if read(UNREADABLE_KEY).is_none() {
        let _kept = write(UNREADABLE_KEY, json);
    }
    true
}

fn saved_library() -> (Option<Library>, bool) {
    let Some(json) = read(LIBRARY_KEY) else {
        return (None, false);
    };
    match library_from_json(&json) {
        Ok(library) => (Some(library), false),
        Err(_) => (None, keep_aside(&json)),
    }
}

fn keep_hand(hand: &HandGrouping) -> Result<(), RepositoryError> {
    if hand.is_empty() {
        forget(HAND_KEY)
    } else {
        write(HAND_KEY, &hand_to_json(hand))
    }
}

impl BrowserRepository {
    fn open() -> Self {
        let persist = persists_by_choice(read(PERSIST_KEY).as_deref());
        let (saved, kept_unreadable) = if persist {
            saved_library()
        } else {
            (None, false)
        };
        let hand = persist.then(|| read(HAND_KEY)).flatten();
        Self {
            memory: InMemoryRepository::new(saved.unwrap_or_default()),
            hand: hand.map_or_else(HandGrouping::default, |json| {
                hand_from_json(&json)
            }),
            persist,
            kept_unreadable,
        }
    }

    fn keep_on_device(&self) -> Result<(), RepositoryError> {
        write(LIBRARY_KEY, &library_to_json(&self.memory.load()?))?;
        keep_hand(&self.hand)?;
        write(PERSIST_KEY, PERSIST_ON)
    }
}

impl LibraryRepository for BrowserRepository {
    fn load(&self) -> Result<Library, RepositoryError> {
        self.memory.load()
    }

    fn save(&mut self, library: &Library) -> Result<(), RepositoryError> {
        self.memory.save(library)?;
        if self.persist {
            write(LIBRARY_KEY, &library_to_json(library))?;
        }
        Ok(())
    }
}

impl HandRepository for BrowserRepository {
    fn load_hand(&self) -> Result<HandGrouping, RepositoryError> {
        Ok(self.hand.clone())
    }

    fn save_hand(
        &mut self,
        hand: &HandGrouping,
    ) -> Result<(), RepositoryError> {
        self.hand = hand.clone();
        if self.persist {
            keep_hand(&self.hand)?;
        }
        Ok(())
    }
}

impl ShelfStorage for BrowserRepository {
    fn keeps(&self) -> bool {
        self.persist
    }

    fn set_keeping(&mut self, on: bool) -> Result<(), RepositoryError> {
        if on {
            self.keep_on_device()?;
        } else {
            forget_on_device()?;
        }
        self.persist = on;
        Ok(())
    }

    fn set_aside_unreadable(&self) -> bool {
        self.kept_unreadable
    }

    fn remembered_view(&self) -> Option<String> {
        self.persist.then(|| read(VIEW_KEY)).flatten()
    }

    fn remember_view(&mut self, choices: &str) -> Result<(), RepositoryError> {
        if self.persist {
            write(VIEW_KEY, choices)?;
        }
        Ok(())
    }
}

#[must_use]
pub fn open_bookshelf() -> Bookshelf {
    Bookshelf::new(BrowserRepository::open())
}
