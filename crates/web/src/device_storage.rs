use hondana_adapters::presenter::Words;
use hondana_adapters::{
    InMemoryRepository, PERSIST_OFF, PERSIST_ON, library_from_json, library_to_json, persists_by_choice,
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

fn write_error() -> RepositoryError {
    RepositoryError::new(Words::SAVE_FAILED)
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
        let storage = device_storage().ok_or_else(write_error)?;
        if on {
            storage.set_item(PERSIST_KEY, PERSIST_ON).map_err(|_| write_error())?;
            storage
                .set_item(LIBRARY_KEY, &library_to_json(&self.memory.load()?))
                .map_err(|_| write_error())?;
        } else {
            storage.remove_item(LIBRARY_KEY).map_err(|_| write_error())?;
            storage.set_item(PERSIST_KEY, PERSIST_OFF).map_err(|_| write_error())?;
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
            let storage = device_storage().ok_or_else(write_error)?;
            storage
                .set_item(LIBRARY_KEY, &library_to_json(library))
                .map_err(|_| write_error())?;
        }
        Ok(())
    }
}
