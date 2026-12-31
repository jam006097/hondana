use std::collections::{BTreeMap, BTreeSet};

use crate::book_name::BookName;
use crate::{Author, Holding, HttpsUrl, SeriesTitle, Store, StoreItemId, Title, Volume, normalize_text};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SortKey {
    #[default]
    Recent,
    Title,
    Author,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ViewQuery {
    pub sort: SortKey,
    pub store: Option<Store>,
    pub search: String,
}

pub(crate) type ReadingOrder = (String, Option<Volume>, String);

fn author_keys(holding: &Holding) -> BTreeSet<String> {
    holding.authors().iter().map(|a| normalize_text(a.as_str())).collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShelfEntry {
    primary: Holding,
    holdings: Vec<Holding>,
}

impl ShelfEntry {
    fn new(primary: Holding) -> Self {
        Self {
            holdings: vec![primary.clone()],
            primary,
        }
    }

    fn is_same_book(&self, other: &Holding) -> bool {
        let title = normalize_text(other.title().as_str());
        let agrees_in_store = self
            .holdings
            .iter()
            .filter(|h| h.store() == other.store())
            .all(|h| normalize_text(h.title().as_str()) == title);
        let mine = self.author_keys();
        let theirs = author_keys(other);
        agrees_in_store && (mine == theirs || !mine.is_disjoint(&theirs))
    }

    pub(crate) fn author_keys(&self) -> BTreeSet<String> {
        self.holdings.iter().flat_map(author_keys).collect()
    }

    pub fn title(&self) -> &Title {
        self.primary.title()
    }

    pub fn authors(&self) -> &[Author] {
        self.primary.authors()
    }

    pub fn cover_url(&self) -> Option<&HttpsUrl> {
        self.holdings.iter().find_map(Holding::cover_url)
    }

    pub fn holdings(&self) -> &[Holding] {
        &self.holdings
    }

    pub fn stores(&self) -> Vec<Store> {
        let mut stores: Vec<Store> = self.holdings.iter().map(Holding::store).collect();
        stores.dedup();
        stores
    }

    pub fn series(&self) -> SeriesTitle {
        SeriesTitle::of(self.title())
    }

    pub(crate) fn reading_order(&self) -> ReadingOrder {
        let series = self.series();
        (
            normalize_text(series.name()),
            series.volume(),
            normalize_text(self.title().as_str()),
        )
    }

    pub fn recent_rank(&self) -> Option<u32> {
        self.holdings.iter().filter_map(Holding::recent_rank).min()
    }

    fn sort_key(&self, sort: SortKey) -> (bool, u32, String, ReadingOrder) {
        match sort {
            SortKey::Recent => {
                let rank = self.recent_rank();
                (
                    rank.is_none(),
                    rank.unwrap_or_default(),
                    String::new(),
                    self.reading_order(),
                )
            }
            SortKey::Title => (false, 0, String::new(), self.reading_order()),
            SortKey::Author => {
                let author = self.authors().first().map(|a| normalize_text(a.as_str()));
                (author.is_none(), 0, author.unwrap_or_default(), self.reading_order())
            }
        }
    }

    fn matches(&self, query: &ViewQuery) -> bool {
        let in_store = query
            .store
            .is_none_or(|store| self.holdings.iter().any(|h| h.store() == store));
        let needle = normalize_text(&query.search);
        let found = needle.is_empty()
            || normalize_text(self.title().as_str()).contains(&needle)
            || self
                .authors()
                .iter()
                .any(|a| normalize_text(a.as_str()).contains(&needle));
        in_store && found
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct StoreChange {
    pub added: usize,
    pub gone: usize,
}

impl StoreChange {
    pub fn is_nothing(self) -> bool {
        self.added == 0 && self.gone == 0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Library {
    by_store: BTreeMap<Store, Vec<Holding>>,
}

impl Library {
    pub fn replace_store(&mut self, store: Store, holdings: Vec<Holding>) {
        let own: Vec<Holding> = holdings.into_iter().filter(|h| h.store() == store).collect();
        if own.is_empty() {
            self.by_store.remove(&store);
        } else {
            self.by_store.insert(store, own);
        }
    }

    pub fn count(&self, store: Store) -> usize {
        self.by_store.get(&store).map_or(0, Vec::len)
    }

    pub fn change_for(&self, store: Store, fresh: &[Holding]) -> StoreChange {
        let known: BTreeSet<&StoreItemId> = self.holdings(store).iter().map(Holding::item_id).collect();
        let incoming: BTreeSet<&StoreItemId> = fresh
            .iter()
            .filter(|h| h.store() == store)
            .map(Holding::item_id)
            .collect();
        StoreChange {
            added: incoming.difference(&known).count(),
            gone: known.difference(&incoming).count(),
        }
    }

    pub fn holdings(&self, store: Store) -> &[Holding] {
        self.by_store.get(&store).map_or(&[], Vec::as_slice)
    }

    fn books(&self) -> Vec<ShelfEntry> {
        let mut books: Vec<ShelfEntry> = Vec::new();
        let mut places: BTreeMap<BookName, Vec<usize>> = BTreeMap::new();
        for holding in self.by_store.values().flatten() {
            let place = books.len();
            let known = places.entry(BookName::of(holding.title())).or_default();
            let same = known
                .iter()
                .copied()
                .find(|at| books.get(*at).is_some_and(|book| book.is_same_book(holding)));
            if let Some(book) = same.and_then(|at| books.get_mut(at)) {
                book.holdings.push(holding.clone());
            } else {
                known.push(place);
                books.push(ShelfEntry::new(holding.clone()));
            }
        }
        books
    }

    pub fn view(&self, query: &ViewQuery) -> Vec<ShelfEntry> {
        let mut entries = self.books();
        entries.retain(|entry| entry.matches(query));
        entries.sort_by_cached_key(|entry| entry.sort_key(query.sort));
        entries
    }
}
