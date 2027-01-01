use std::collections::BTreeMap;

use crate::holding::Store;
use crate::shelf::ShelfEntry;
use crate::text::normalize_text;
use crate::values::StoreItemId;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Placement {
    Alone,
    Into(String),
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HandGrouping {
    placed: BTreeMap<(Store, StoreItemId), Placement>,
}

impl HandGrouping {
    pub fn place(
        &mut self,
        books: impl IntoIterator<Item = (Store, StoreItemId)>,
        placement: &Placement,
    ) {
        for book in books {
            self.placed.insert(book, placement.clone());
        }
    }

    pub fn forget(
        &mut self,
        books: impl IntoIterator<Item = (Store, StoreItemId)>,
    ) {
        for book in books {
            self.placed.remove(&book);
        }
    }

    pub fn is_empty(&self) -> bool {
        self.placed.is_empty()
    }

    pub fn len(&self) -> usize {
        self.placed.len()
    }

    pub fn placements(
        &self,
    ) -> impl Iterator<Item = (&(Store, StoreItemId), &Placement)> {
        self.placed.iter()
    }

    pub fn placement_of(&self, entry: &ShelfEntry) -> Option<&Placement> {
        entry.holdings().iter().find_map(|holding| {
            self.placed
                .get(&(holding.store(), holding.item_id().clone()))
        })
    }

    pub fn undo(&mut self, name: &str, entries: &[ShelfEntry]) {
        let key = normalize_text(name);
        let touched: Vec<&ShelfEntry> = entries
            .iter()
            .filter(|entry| self.touches(entry, &key))
            .collect();
        for entry in touched {
            self.placed.retain(|(store, item), _| {
                !entry
                    .holdings()
                    .iter()
                    .any(|h| h.store() == *store && h.item_id() == item)
            });
        }
    }

    fn touches(&self, entry: &ShelfEntry, key: &str) -> bool {
        let from_here = normalize_text(entry.series().name()) == key;
        match self.placement_of(entry) {
            Some(Placement::Into(name)) => {
                from_here || normalize_text(name) == key
            }
            Some(Placement::Alone) => from_here,
            None => false,
        }
    }
}
