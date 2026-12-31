pub mod desktop;
mod import;
pub mod presenter;
mod reading_place;
mod storage;

pub use import::{ImportError, ImportResult, parse_from_store, parse_import, parse_message, store_for_origin};
pub use storage::{
    InMemoryRepository, PERSIST_ON, StorageError, library_from_json, library_to_json, opt_out_marker,
    persists_by_choice,
};
