mod error;
#[cfg(feature = "test-support")]
pub mod fixtures;
mod holding;
mod shelf;
mod text;
mod values;

pub use error::DomainError;
pub use holding::{DedupeKey, Holding, HoldingDraft, Store, dedupe_key};
pub use shelf::{Library, ShelfEntry, SortKey, ViewQuery};
pub use text::normalize_text;
pub use values::{Author, HttpsUrl, Percent, StoreItemId, Title};
