use hondana_domain::{
    Grouping, HandGrouping, Holding, Library, ShelfEntry, ShelfGroup, Store,
    StoreChange, StoreItemId, ViewQuery, group_entries_by_hand,
};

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoreRead {
    Replaced(usize),
    KeptOnEmptyList,
}

pub fn read_store_list<R: LibraryRepository>(
    repository: &mut R,
    store: Store,
    holdings: Vec<Holding>,
) -> Result<StoreRead, RepositoryError> {
    let had_books = !repository.load()?.holdings(store).is_empty();
    if holdings.is_empty() && had_books {
        return Ok(StoreRead::KeptOnEmptyList);
    }
    import_holdings(repository, store, holdings).map(StoreRead::Replaced)
}

fn save_if_changed<R: LibraryRepository>(
    repository: &mut R,
    change: impl FnOnce(&mut Library),
) -> Result<bool, RepositoryError> {
    let before = repository.load()?;
    let mut library = before.clone();
    change(&mut library);
    let changed = library != before;
    if changed {
        repository.save(&library)?;
    }
    Ok(changed)
}

pub fn refresh_known_books<R: LibraryRepository>(
    repository: &mut R,
    store: Store,
    fresh: &[Holding],
) -> Result<bool, RepositoryError> {
    save_if_changed(repository, |library| library.refresh_known(store, fresh))
}

pub fn record_opening<R: LibraryRepository>(
    repository: &mut R,
    store: Store,
    item: &StoreItemId,
) -> Result<bool, RepositoryError> {
    save_if_changed(repository, |library| {
        library.mark_opened(store, item);
    })
}

pub fn preview_import<R: LibraryRepository>(
    repository: &R,
    store: Store,
    fresh: &[Holding],
) -> Result<StoreChange, RepositoryError> {
    Ok(repository.load()?.change_for(store, fresh))
}

pub fn preview_arrivals<R: LibraryRepository>(
    repository: &R,
    store: Store,
    fresh: &[Holding],
) -> Result<Vec<StoreItemId>, RepositoryError> {
    Ok(repository.load()?.arrivals(store, fresh))
}

pub fn view_shelf<R: LibraryRepository>(
    repository: &R,
    query: &ViewQuery,
) -> Result<Vec<ShelfEntry>, RepositoryError> {
    Ok(repository.load()?.view(query))
}

pub fn view_groups<R: LibraryRepository>(
    repository: &R,
    query: &ViewQuery,
    grouping: Grouping,
) -> Result<Vec<ShelfGroup>, RepositoryError> {
    view_groups_by_hand(repository, query, grouping, &HandGrouping::default())
}

pub fn view_groups_by_hand<R: LibraryRepository>(
    repository: &R,
    query: &ViewQuery,
    grouping: Grouping,
    hand: &HandGrouping,
) -> Result<Vec<ShelfGroup>, RepositoryError> {
    let searching = !query.search.trim().is_empty();
    let shown_as = if searching {
        Grouping::Separate
    } else {
        grouping
    };
    let entries = view_shelf(repository, query)?;
    Ok(group_entries_by_hand(entries, shown_as, hand))
}

pub fn clear_library<R: LibraryRepository>(
    repository: &mut R,
) -> Result<(), RepositoryError> {
    repository.save(&Library::default())
}
