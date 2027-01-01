use std::collections::{BTreeMap, BTreeSet};

use crate::book_name::BookName;
use crate::holding::Standing;
use crate::holding::{Holding, Store};
use crate::shelf::{ShelfEntry, ViewQuery};
use crate::values::StoreItemId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct StoreChange {
    pub added: usize,
    pub gone: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Library {
    by_store: BTreeMap<Store, Vec<Holding>>,
}

fn standings(holdings: &[Holding]) -> BTreeMap<StoreItemId, Standing> {
    holdings
        .iter()
        .map(|h| (h.item_id().clone(), h.standing()))
        .collect()
}

fn remember_places_of_an_older_shelf(holdings: &mut [Holding]) {
    let from_this_version = holdings
        .iter()
        .any(|h| h.store_place().is_some() || h.opened_here());
    if from_this_version {
        return;
    }
    for held in holdings {
        let standing = held.standing();
        held.set_standing(Standing {
            store_place: standing.recent_rank,
            ..standing
        });
    }
}

fn in_store_order(holdings: &[Holding]) -> Vec<StoreItemId> {
    let mut placed: Vec<(u32, StoreItemId)> = holdings
        .iter()
        .filter_map(|h| Some((h.recent_rank()?, h.item_id().clone())))
        .collect();
    placed.sort_unstable();
    placed.into_iter().map(|(_, id)| id).collect()
}

fn viewed_since(
    order: &[StoreItemId],
    known: &BTreeMap<StoreItemId, Standing>,
) -> usize {
    let mut nearest_behind = u32::MAX;
    let mut viewed = 0;
    for (place, id) in order.iter().enumerate().rev() {
        let Some(earlier_place) = known.get(id).and_then(|s| s.store_place)
        else {
            continue;
        };
        if earlier_place < nearest_behind {
            nearest_behind = earlier_place;
        } else {
            viewed = viewed.max(place.saturating_add(1));
        }
    }
    viewed
}

fn owned_ids(holdings: &[Holding], store: Store) -> BTreeSet<&StoreItemId> {
    holdings
        .iter()
        .filter(|h| h.store() == store && !h.is_sample())
        .map(Holding::item_id)
        .collect()
}

fn listed_once(store: Store, mut listed: Vec<Holding>) -> Vec<Holding> {
    listed.retain(|h| h.store() == store);
    let owned: BTreeSet<StoreItemId> =
        owned_ids(&listed, store).into_iter().cloned().collect();
    let mut seen = BTreeSet::new();
    listed.retain(|h| {
        let bought_too = h.is_sample() && owned.contains(h.item_id());
        !bought_too && seen.insert(h.item_id().clone())
    });
    listed
}

#[derive(Default)]
struct Gathered {
    books: Vec<ShelfEntry>,
    places: BTreeMap<BookName, Vec<usize>>,
}

impl Gathered {
    fn find(
        &self,
        name: &BookName,
        same: impl Fn(&ShelfEntry) -> bool,
    ) -> Option<usize> {
        self.places
            .get(name)?
            .iter()
            .copied()
            .find(|at| self.books.get(*at).is_some_and(&same))
    }

    fn put(&mut self, name: BookName, holding: &Holding) {
        let place = self.books.len();
        let same = self.find(&name, |book| book.is_same_book(holding));
        if let Some(book) = same.and_then(|at| self.books.get_mut(at)) {
            book.add(holding.clone());
        } else {
            self.places.entry(name).or_default().push(place);
            self.books.push(ShelfEntry::new(holding.clone()));
        }
    }
}

fn opened_here(
    known: &BTreeMap<StoreItemId, Standing>,
    item: &StoreItemId,
) -> bool {
    known.get(item).is_some_and(|standing| standing.opened_here)
}

fn keep_standing(
    holding: Holding,
    known: &BTreeMap<StoreItemId, Standing>,
) -> Holding {
    let before = known.get(holding.item_id()).copied().unwrap_or_default();
    let store_place = holding.recent_rank();
    holding.standing_at(Standing {
        store_place,
        ..before
    })
}

impl Library {
    pub fn restore(saved: Vec<Holding>) -> Self {
        let mut library = Self::default();
        for holding in saved {
            library
                .by_store
                .entry(holding.store())
                .or_default()
                .push(holding);
        }
        for (store, holdings) in &mut library.by_store {
            *holdings = listed_once(*store, std::mem::take(holdings));
            remember_places_of_an_older_shelf(holdings);
        }
        library
    }

    pub fn refresh_known(&mut self, store: Store, fresh: &[Holding]) {
        let of_store = || fresh.iter().filter(|h| h.store() == store);
        let samples = of_store().filter(|h| h.is_sample());
        let owned = of_store().filter(|h| !h.is_sample());
        let arrived: BTreeMap<&StoreItemId, &Holding> =
            samples.chain(owned).map(|h| (h.item_id(), h)).collect();
        let updated = self
            .holdings(store)
            .iter()
            .map(|held| {
                arrived
                    .get(held.item_id())
                    .filter(|h| h.is_sample() || !held.is_sample())
                    .map_or_else(
                        || held.clone().standing_at(Standing::default()),
                        |h| (*h).clone(),
                    )
            })
            .collect();
        self.replace_store(store, updated);
    }

    pub fn mark_opened(&mut self, store: Store, item: &StoreItemId) -> bool {
        let on_shelf = self.holdings(store).iter().any(|h| h.item_id() == item);
        if on_shelf {
            self.place(store, item, 0);
            self.set_opened_here(store, item, true);
        }
        on_shelf
    }

    fn set_opened_here(
        &mut self,
        store: Store,
        item: &StoreItemId,
        opened_here: bool,
    ) {
        for held in self.by_store.get_mut(&store).into_iter().flatten() {
            if held.item_id() == item {
                let standing = held.standing();
                held.set_standing(Standing {
                    opened_here,
                    ..standing
                });
            }
        }
    }

    fn behind_books_opened_here(&self) -> u32 {
        let mut placed: Vec<(u32, bool)> = self
            .by_store
            .values()
            .flatten()
            .filter_map(|h| Some((h.recent_rank()?, h.opened_here())))
            .collect();
        placed.sort_unstable();
        placed
            .into_iter()
            .take_while(|(_, opened_here)| *opened_here)
            .last()
            .map_or(0, |(rank, _)| rank.saturating_add(1))
    }

    fn put_first_list(&mut self, store: Store, holdings: Vec<Holding>) {
        let start = self.behind_books_opened_here();
        let placed = holdings
            .into_iter()
            .map(|h| {
                let standing = h.standing();
                h.standing_at(Standing {
                    recent_rank: standing
                        .recent_rank
                        .map(|rank| rank.saturating_add(start)),
                    store_place: standing.recent_rank,
                    ..standing
                })
            })
            .collect();
        self.by_store.insert(store, placed);
    }

    pub fn replace_store(&mut self, store: Store, holdings: Vec<Holding>) {
        let own = listed_once(store, holdings);
        if own.is_empty() {
            self.by_store.remove(&store);
            return;
        }
        let known = standings(self.holdings(store));
        if known.values().all(|s| s.recent_rank.is_none()) {
            self.put_first_list(store, own);
            return;
        }
        let order = in_store_order(&own);
        let kept = own.into_iter().map(|h| keep_standing(h, &known)).collect();
        self.by_store.insert(store, kept);
        self.follow_the_store(store, &order, &known);
        self.place_newcomers(store, &order);
    }

    fn follow_the_store(
        &mut self,
        store: Store,
        order: &[StoreItemId],
        known: &BTreeMap<StoreItemId, Standing>,
    ) {
        let (viewed, earlier) = order
            .split_at_checked(viewed_since(order, known))
            .unwrap_or_default();
        self.place_viewed(store, viewed, order, known);
        let all_caught_up = !earlier
            .iter()
            .skip(usize::from(viewed.is_empty()))
            .any(|item| opened_here(known, item));
        let first = order.first().filter(|_| all_caught_up);
        for caught_up in viewed.iter().chain(first) {
            self.set_opened_here(store, caught_up, false);
        }
    }

    fn place_viewed(
        &mut self,
        store: Store,
        viewed: &[StoreItemId],
        order: &[StoreItemId],
        known: &BTreeMap<StoreItemId, Standing>,
    ) {
        let mut next_rank = 0;
        for (place, item) in viewed.iter().enumerate() {
            if opened_here(known, item) {
                let read_before =
                    order.get(place.saturating_add(1)..).unwrap_or_default();
                next_rank = self.keep_ahead_of(store, item, read_before);
            } else if self.rank_of(store, item).is_some() {
                self.place(store, item, next_rank);
            } else {
                continue;
            }
            next_rank = next_rank.saturating_add(1);
        }
    }

    fn keep_ahead_of(
        &mut self,
        store: Store,
        item: &StoreItemId,
        read_before: &[StoreItemId],
    ) -> u32 {
        let rank = self.rank_of(store, item).unwrap_or_default();
        let overtaken = read_before
            .iter()
            .filter_map(|book| self.rank_of(store, book))
            .filter(|ahead| *ahead < rank)
            .min();
        if let Some(ahead) = overtaken {
            self.place(store, item, ahead);
        }
        overtaken.unwrap_or(rank)
    }

    fn place_newcomers(&mut self, store: Store, order: &[StoreItemId]) {
        let mut ahead: Option<u32> = None;
        for item in order {
            if let Some(rank) = self.rank_of(store, item) {
                ahead = Some(rank);
                continue;
            }
            let rank = ahead.map_or_else(
                || self.first_rank(store, order),
                |rank| rank.saturating_add(1),
            );
            self.place(store, item, rank);
            ahead = Some(rank);
        }
    }

    fn first_rank(&self, store: Store, order: &[StoreItemId]) -> u32 {
        order
            .iter()
            .find_map(|item| self.rank_of(store, item))
            .unwrap_or_default()
    }

    fn rank_of(&self, store: Store, item: &StoreItemId) -> Option<u32> {
        self.holdings(store)
            .iter()
            .find(|h| h.item_id() == item)
            .and_then(Holding::recent_rank)
    }

    fn place(&mut self, store: Store, item: &StoreItemId, rank: u32) {
        for (shelf, holdings) in &mut self.by_store {
            for held in holdings {
                if *shelf == store && held.item_id() == item {
                    held.set_rank(rank);
                } else if let Some(behind) =
                    held.recent_rank().filter(|current| *current >= rank)
                {
                    held.set_rank(behind.saturating_add(1));
                }
            }
        }
    }

    pub fn count(&self, store: Store) -> usize {
        self.holdings(store)
            .iter()
            .filter(|h| !h.is_sample())
            .count()
    }

    pub fn sample_count(&self) -> usize {
        self.books(true)
            .iter()
            .filter(|entry| entry.is_sample())
            .count()
    }

    pub fn stores(&self) -> Vec<Store> {
        self.by_store.keys().copied().collect()
    }

    pub fn change_for(&self, store: Store, fresh: &[Holding]) -> StoreChange {
        let known = owned_ids(self.holdings(store), store);
        let incoming = owned_ids(fresh, store);
        let listed: BTreeSet<&StoreItemId> =
            fresh.iter().map(Holding::item_id).collect();
        StoreChange {
            added: incoming.difference(&known).count(),
            gone: known.difference(&listed).count(),
        }
    }

    pub fn arrivals(
        &self,
        store: Store,
        fresh: &[Holding],
    ) -> Vec<StoreItemId> {
        if self.holdings(store).is_empty() {
            return Vec::new();
        }
        let known = owned_ids(self.holdings(store), store);
        fresh
            .iter()
            .filter(|h| h.store() == store && !h.is_sample())
            .map(Holding::item_id)
            .filter(|id| !known.contains(id))
            .cloned()
            .collect()
    }

    pub fn holdings(&self, store: Store) -> &[Holding] {
        self.by_store.get(&store).map_or(&[], Vec::as_slice)
    }

    fn books(&self, show_samples: bool) -> Vec<ShelfEntry> {
        let (samples, owned): (Vec<&Holding>, Vec<&Holding>) = self
            .by_store
            .values()
            .flatten()
            .partition(|h| h.is_sample());
        let mut bought = Gathered::default();
        for holding in owned {
            bought.put(BookName::of(holding.title()), holding);
        }
        if !show_samples {
            return bought.books;
        }
        let mut trials = Gathered::default();
        for sample in samples {
            let full_version = BookName::of_full_version(sample.title());
            if bought
                .find(&full_version, |book| book.is_full_version_of(sample))
                .is_none()
            {
                trials.put(BookName::of(sample.title()), sample);
            }
        }
        bought.books.append(&mut trials.books);
        bought.books
    }

    pub fn view(&self, query: &ViewQuery) -> Vec<ShelfEntry> {
        let mut entries = self.books(query.show_samples);
        entries.retain(|entry| entry.matches(query));
        if let Some(store) = query.store {
            for entry in &mut entries {
                entry.put_first(store);
            }
        }
        entries.sort_by_cached_key(|entry| entry.sort_key(query.sort));
        entries
    }
}
