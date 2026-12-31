pub mod desktop;
mod import;
pub mod presenter;
mod reading_place;
mod storage;

pub use import::{
    ImportError, ImportResult, parse_from_store, parse_import, store_for_origin,
};
pub use storage::{
    InMemoryRepository, PERSIST_OFF, PERSIST_ON, StorageError,
    library_from_json, library_to_json, persists_by_choice,
};
