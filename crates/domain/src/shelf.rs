use std::collections::BTreeMap;

use crate::{Author, DedupeKey, Holding, HttpsUrl, Store, Title, dedupe_key, normalize_text};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SortKey {
    #[default]
    Title,
    Author,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ViewQuery {
    pub sort: SortKey,
    pub store: Option<Store>,
    pub search: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShelfEntry {
    primary: Holding,
    holdings: Vec<Holding>,
}

impl ShelfEntry {
    fn new(primary: Holding, others: Vec<Holding>) -> Self {
        let mut holdings = vec![primary.clone()];
        holdings.extend(others);
        Self { primary, holdings }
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

    fn sort_key(&self, sort: SortKey) -> (bool, String, String) {
        let title = normalize_text(self.title().as_str());
        match sort {
            SortKey::Title => (false, title, String::new()),
            SortKey::Author => {
                let author = self.authors().first().map(|a| normalize_text(a.as_str()));
                (author.is_none(), author.unwrap_or_default(), title)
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

    pub fn holdings(&self, store: Store) -> &[Holding] {
        self.by_store.get(&store).map_or(&[], Vec::as_slice)
    }

    pub fn view(&self, query: &ViewQuery) -> Vec<ShelfEntry> {
        let mut order: Vec<DedupeKey> = Vec::new();
        let mut grouped: BTreeMap<DedupeKey, Vec<Holding>> = BTreeMap::new();
        for holding in self.by_store.values().flatten() {
            let key = dedupe_key(holding);
            if !grouped.contains_key(&key) {
                order.push(key.clone());
            }
            grouped.entry(key).or_default().push(holding.clone());
        }
        let mut entries: Vec<ShelfEntry> = order
            .into_iter()
            .filter_map(|key| grouped.remove(&key))
            .filter_map(|holdings| {
                let mut rest = holdings.into_iter();
                rest.next().map(|primary| ShelfEntry::new(primary, rest.collect()))
            })
            .filter(|entry| entry.matches(query))
            .collect();
        entries.sort_by_cached_key(|entry| entry.sort_key(query.sort));
        entries
    }
}
