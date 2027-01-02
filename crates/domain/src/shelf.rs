use std::collections::BTreeSet;

use crate::holding::{Holding, Store};
use crate::series::SeriesTitle;
use crate::text::{normalize_text, search_key, search_words};
use crate::values::{Author, HttpsUrl, Title};
use crate::volume::Volume;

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
    pub show_samples: bool,
}

pub(crate) type ReadingOrder = (String, Option<Volume>, String);

fn author_keys(holding: &Holding) -> BTreeSet<String> {
    holding
        .authors()
        .iter()
        .map(|a| normalize_text(a.as_str()))
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShelfEntry {
    primary: Holding,
    holdings: Vec<Holding>,
}

impl ShelfEntry {
    pub(crate) fn new(primary: Holding) -> Self {
        Self {
            holdings: vec![primary.clone()],
            primary,
        }
    }

    pub(crate) fn add(&mut self, holding: Holding) {
        self.holdings.push(holding);
    }

    pub(crate) fn put_first(&mut self, store: Store) {
        self.holdings.sort_by_key(|h| h.store() != store);
    }

    pub(crate) fn shares_an_author_with(&self, other: &Holding) -> bool {
        let mine = self.author_keys();
        let theirs = author_keys(other);
        mine == theirs || !mine.is_disjoint(&theirs)
    }

    pub(crate) fn is_full_version_of(&self, sample: &Holding) -> bool {
        sample.authors().is_empty() || self.shares_an_author_with(sample)
    }

    pub fn is_sample(&self) -> bool {
        self.primary.is_sample()
    }

    pub(crate) fn is_same_book(&self, other: &Holding) -> bool {
        let title = normalize_text(other.title().as_str());
        let agrees_in_store = self
            .holdings
            .iter()
            .filter(|h| h.store() == other.store())
            .all(|h| normalize_text(h.title().as_str()) == title);
        agrees_in_store && self.shares_an_author_with(other)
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
        let mut stores: Vec<Store> =
            self.holdings.iter().map(Holding::store).collect();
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

    pub(crate) fn sort_key(
        &self,
        sort: SortKey,
    ) -> (bool, u32, String, ReadingOrder) {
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
                let author =
                    self.authors().first().map(|a| normalize_text(a.as_str()));
                (
                    author.is_none(),
                    0,
                    author.unwrap_or_default(),
                    self.reading_order(),
                )
            }
        }
    }

    pub(crate) fn matches(&self, query: &ViewQuery) -> bool {
        let in_store = query.store.is_none_or(|store| {
            self.holdings.iter().any(|h| h.store() == store)
        });
        let places: Vec<String> = std::iter::once(self.title().as_str())
            .chain(self.authors().iter().map(Author::as_str))
            .map(search_key)
            .collect();
        let found = search_words(&query.search).iter().all(|word| {
            places.iter().any(|place| place.contains(word.as_str()))
        });
        in_store && found
    }
}
