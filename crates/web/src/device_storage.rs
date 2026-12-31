use hondana_adapters::presenter::Words;
use hondana_adapters::{
    InMemoryRepository, PERSIST_OFF, PERSIST_ON, library_from_json,
    library_to_json, persists_by_choice,
};
use hondana_application::{LibraryRepository, RepositoryError};
use hondana_domain::Library;
use web_sys::Storage;

const LIBRARY_KEY: &str = "hondana.library.v1";
const PERSIST_KEY: &str = "hondana.persist";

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

#[derive(Debug)]
pub struct BrowserRepository {
    memory: InMemoryRepository,
    persist: bool,
}

impl BrowserRepository {
    pub fn open() -> Self {
        let persist = persists_by_choice(read(PERSIST_KEY).as_deref());
        let saved = if persist {
            read(LIBRARY_KEY).and_then(|json| library_from_json(&json).ok())
        } else {
            None
        };
        Self {
            memory: InMemoryRepository::new(saved.unwrap_or_default()),
            persist,
        }
    }

    pub fn persists(&self) -> bool {
        self.persist
    }

    pub fn set_persist(&mut self, on: bool) -> Result<(), RepositoryError> {
        if on {
            write(PERSIST_KEY, PERSIST_ON)?;
            write(LIBRARY_KEY, &library_to_json(&self.memory.load()?))?;
        } else {
            forget(LIBRARY_KEY)?;
            write(PERSIST_KEY, PERSIST_OFF)?;
        }
        self.persist = on;
        Ok(())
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
