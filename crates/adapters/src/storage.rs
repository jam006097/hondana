use hondana_application::{LibraryRepository, RepositoryError};
use hondana_domain::{
    DomainError, Holding, HoldingDraft, HttpsUrl, Library, Percent, Store,
    StoreItemId, Title,
};
use serde::{Deserialize, Serialize};

use crate::import::{authors_from_store, edition};
use crate::reading_place::instead_of_sales_page;

const STORAGE_VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
struct StoredLibrary {
    version: u32,
    holdings: Vec<StoredHolding>,
}

#[derive(Serialize, Deserialize)]
struct StoredHolding {
    store: String,
    item_id: String,
    title: String,
    authors: Vec<String>,
    cover_url: Option<String>,
    percent_read: Option<u8>,
    open_url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    recent_rank: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    store_place: Option<u32>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    opened_here: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    sample: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StorageError {
    InvalidJson,
    UnsupportedVersion,
    UnknownStore,
    Domain(DomainError),
}

impl core::fmt::Display for StorageError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::InvalidJson => f.write_str("保存データが壊れています"),
            Self::UnsupportedVersion => f.write_str("保存データの版が違います"),
            Self::UnknownStore => {
                f.write_str("保存データに知らないストアがあります")
            }
            Self::Domain(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for StorageError {}

impl From<DomainError> for StorageError {
    fn from(error: DomainError) -> Self {
        Self::Domain(error)
    }
}

fn store_code(store: Store) -> &'static str {
    match store {
        Store::Kindle => "kindle",
        Store::Kobo => "kobo",
        Store::Honto => "honto",
    }
}

fn store_from_code(code: &str) -> Result<Store, StorageError> {
    Store::ALL
        .into_iter()
        .find(|s| store_code(*s) == code)
        .ok_or(StorageError::UnknownStore)
}

fn to_stored(holding: &Holding) -> StoredHolding {
    StoredHolding {
        store: store_code(holding.store()).to_owned(),
        item_id: holding.item_id().as_str().to_owned(),
        title: holding.title().as_str().to_owned(),
        authors: holding
            .authors()
            .iter()
            .map(|a| a.as_str().to_owned())
            .collect(),
        cover_url: holding.cover_url().map(|u| u.as_str().to_owned()),
        percent_read: holding.percent_read().map(Percent::value),
        open_url: holding.open_url().as_str().to_owned(),
        recent_rank: holding.recent_rank(),
        store_place: holding.store_place(),
        opened_here: holding.opened_here(),
        sample: holding.marked_by_store(),
    }
}

fn from_stored(stored: StoredHolding) -> Result<Holding, StorageError> {
    let store = store_from_code(&stored.store)?;
    let open_url =
        instead_of_sales_page(store, &stored.item_id, stored.open_url);
    Holding::new(HoldingDraft {
        store,
        item_id: StoreItemId::parse(&stored.item_id)?,
        title: Title::parse(&stored.title)?,
        authors: authors_from_store(store, &stored.authors),
        cover_url: stored.cover_url.map(|u| HttpsUrl::parse(&u)).transpose()?,
        percent_read: stored.percent_read.map(Percent::new).transpose()?,
        open_url: HttpsUrl::parse(&open_url)?,
        recent_rank: stored.recent_rank,
        store_place: stored.store_place,
        opened_here: stored.opened_here,
        edition: edition(stored.sample),
    })
    .map_err(StorageError::from)
}

pub fn library_to_json(library: &Library) -> String {
    let holdings = Store::ALL
        .into_iter()
        .flat_map(|s| library.holdings(s).iter().map(to_stored))
        .collect();
    serde_json::to_string(&StoredLibrary {
        version: STORAGE_VERSION,
        holdings,
    })
    .unwrap_or_default()
}

pub fn library_from_json(json: &str) -> Result<Library, StorageError> {
    let stored: StoredLibrary =
        serde_json::from_str(json).map_err(|_| StorageError::InvalidJson)?;
    if stored.version != STORAGE_VERSION {
        return Err(StorageError::UnsupportedVersion);
    }
    let holdings = stored
        .holdings
        .into_iter()
        .map(from_stored)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Library::restore(holdings))
}

#[derive(Debug, Default)]
pub struct InMemoryRepository {
    library: Library,
}

impl InMemoryRepository {
    pub fn new(library: Library) -> Self {
        Self { library }
    }
}

impl LibraryRepository for InMemoryRepository {
    fn load(&self) -> Result<Library, RepositoryError> {
        Ok(self.library.clone())
    }

    fn save(&mut self, library: &Library) -> Result<(), RepositoryError> {
        self.library = library.clone();
        Ok(())
    }
}

pub const PERSIST_ON: &str = "1";
pub const PERSIST_OFF: &str = "0";

pub fn persists_by_choice(stored: Option<&str>) -> bool {
    stored != Some(PERSIST_OFF)
}
