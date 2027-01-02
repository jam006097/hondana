pub mod desktop;
mod hand_storage;
mod import;
mod login_news;
pub mod presenter;
mod reading_place;
mod storage;
mod store_code;
mod store_profile;

pub use hand_storage::{hand_from_json, hand_to_json};
pub use import::{
    ImportError, ImportResult, parse_from_store, parse_import, store_for_origin,
};
pub use storage::{
    InMemoryRepository, PERSIST_OFF, PERSIST_ON, StorageError,
    library_from_json, library_to_json, persists_by_choice,
};
pub use store_profile::{
    BookOpening, IdShape, ListShape, ReaderHost, ReadingPlace, StoreProfile,
    profile,
};
