use hondana_domain::{
    Grouping, HandGrouping, Holding, Library, ShelfEntry, ShelfGroup, Store,
    StoreChange, StoreItemId, ViewQuery, group_entries_by_hand,
};

use crate::repository::{LibraryRepository, RepositoryError};

pub(crate) fn import_holdings<R: LibraryRepository + ?Sized>(
    repository: &mut R,
    store: Store,
    holdings: Vec<Holding>,
) -> Result<usize, RepositoryError> {
    let mut library = repository.load()?;
    library.replace_store(store, holdings);
    repository.save(&library)?;
    Ok(library.count(store))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoreRead {
    Replaced {
        count: usize,
        arrivals: Vec<StoreItemId>,
    },
    KeptOnEmptyList,
}

pub(crate) fn read_store_list<R: LibraryRepository + ?Sized>(
    repository: &mut R,
    store: Store,
    holdings: Vec<Holding>,
) -> Result<StoreRead, RepositoryError> {
    let had_books = !repository.load()?.holdings(store).is_empty();
    if holdings.is_empty() && had_books {
        return Ok(StoreRead::KeptOnEmptyList);
    }
    let arrivals =
        preview_arrivals(repository, store, &holdings).unwrap_or_default();
    import_holdings(repository, store, holdings)
        .map(|count| StoreRead::Replaced { count, arrivals })
}

fn save_if_changed<R: LibraryRepository + ?Sized>(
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

pub(crate) fn record_opening<R: LibraryRepository + ?Sized>(
    repository: &mut R,
    store: Store,
    item: &StoreItemId,
) -> Result<bool, RepositoryError> {
    save_if_changed(repository, |library| {
        library.mark_opened(store, item);
    })
}

pub(crate) fn preview_import<R: LibraryRepository + ?Sized>(
    repository: &R,
    store: Store,
    fresh: &[Holding],
) -> Result<StoreChange, RepositoryError> {
    Ok(repository.load()?.change_for(store, fresh))
}

pub(crate) fn preview_arrivals<R: LibraryRepository + ?Sized>(
    repository: &R,
    store: Store,
    fresh: &[Holding],
) -> Result<Vec<StoreItemId>, RepositoryError> {
    Ok(repository.load()?.arrivals(store, fresh))
}

pub(crate) fn view_shelf<R: LibraryRepository + ?Sized>(
    repository: &R,
    query: &ViewQuery,
) -> Result<Vec<ShelfEntry>, RepositoryError> {
    Ok(repository.load()?.view(query))
}

pub(crate) fn view_groups_by_hand<R: LibraryRepository + ?Sized>(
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

pub(crate) fn clear_library<R: LibraryRepository + ?Sized>(
    repository: &mut R,
) -> Result<(), RepositoryError> {
    repository.save(&Library::default())
}
