use hondana_domain::{Holding, Library, ShelfEntry, Store, ViewQuery};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepositoryError(String);

impl RepositoryError {
    pub fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }
}

impl core::fmt::Display for RepositoryError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for RepositoryError {}

pub trait LibraryRepository {
    fn load(&self) -> Result<Library, RepositoryError>;
    fn save(&mut self, library: &Library) -> Result<(), RepositoryError>;
}

pub fn import_holdings<R: LibraryRepository>(
    repository: &mut R,
    store: Store,
    holdings: Vec<Holding>,
) -> Result<usize, RepositoryError> {
    let mut library = repository.load()?;
    library.replace_store(store, holdings);
    repository.save(&library)?;
    Ok(library.count(store))
}

pub fn view_shelf<R: LibraryRepository>(repository: &R, query: &ViewQuery) -> Result<Vec<ShelfEntry>, RepositoryError> {
    Ok(repository.load()?.view(query))
}

pub fn clear_library<R: LibraryRepository>(repository: &mut R) -> Result<(), RepositoryError> {
    repository.save(&Library::default())
}
