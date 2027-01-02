use std::collections::{BTreeMap, BTreeSet};

use crate::hand::{HandGrouping, Placement};
use crate::holding::Store;
use crate::shelf::ShelfEntry;
use crate::text::normalize_text;

const SMALLEST_GAP_CHECKED: u32 = 4;
const LARGEST_GAP_CHECKED: usize = 50;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Grouping {
    #[default]
    Series,
    Author,
    Separate,
}

const FINISHED_PERCENT: u8 = 90;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NextRead<'a> {
    Continue(&'a ShelfEntry),
    Next(&'a ShelfEntry),
}

fn whole_volume(entry: &ShelfEntry) -> Option<u32> {
    entry
        .series()
        .volume()
        .and_then(crate::volume::Volume::whole_number)
}

fn read_partway(entry: &ShelfEntry) -> bool {
    let furthest = entry
        .holdings()
        .iter()
        .filter_map(crate::holding::Holding::percent_read)
        .map(crate::values::Percent::value)
        .max();
    furthest.is_some_and(|percent| percent < FINISHED_PERCENT)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bundle {
    name: String,
    entries: Vec<ShelfEntry>,
    by_hand: bool,
}

impl Bundle {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn entries(&self) -> &[ShelfEntry] {
        &self.entries
    }

    pub fn by_hand(&self) -> bool {
        self.by_hand
    }

    pub fn next_to_read(&self) -> Option<NextRead<'_>> {
        let last = self
            .entries
            .iter()
            .filter(|entry| entry.recent_rank().is_some())
            .min_by_key(|entry| entry.recent_rank())?;
        let opened = whole_volume(last)?;
        if read_partway(last) {
            return Some(NextRead::Continue(last));
        }
        self.entries
            .iter()
            .filter(|entry| !entry.is_sample())
            .filter_map(|entry| Some((whole_volume(entry)?, entry)))
            .filter(|(number, _)| *number > opened)
            .min_by_key(|(number, _)| *number)
            .map(|(_, entry)| NextRead::Next(entry))
    }

    pub fn missing_volumes(&self) -> Vec<u32> {
        let owned: BTreeSet<u32> = self
            .entries
            .iter()
            .filter(|entry| !entry.is_sample())
            .filter_map(|entry| {
                entry
                    .series()
                    .volume()
                    .and_then(crate::volume::Volume::whole_number)
            })
            .collect();
        let (Some(first), Some(last)) =
            (owned.first().copied(), owned.last().copied())
        else {
            return Vec::new();
        };
        let missing: Vec<u32> =
            (first..=last).filter(|n| !owned.contains(n)).collect();
        if last < SMALLEST_GAP_CHECKED || missing.len() > LARGEST_GAP_CHECKED {
            return Vec::new();
        }
        missing
    }

    pub fn count(&self, store: Store) -> usize {
        self.entries
            .iter()
            .filter(|entry| {
                !entry.is_sample() && entry.stores().contains(&store)
            })
            .count()
    }

    pub fn sample_count(&self) -> usize {
        self.entries
            .iter()
            .filter(|entry| entry.is_sample())
            .count()
    }

    pub fn owned_count(&self) -> usize {
        self.entries.len().saturating_sub(self.sample_count())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShelfGroup {
    Single(ShelfEntry),
    Series(Bundle),
    Author(Bundle),
}

enum Key {
    Alone,
    Auto(String),
    Hand(String),
}

struct Gathering {
    first: usize,
    name: String,
    authors: BTreeSet<String>,
    entries: Vec<ShelfEntry>,
    by_hand: bool,
}

impl Gathering {
    fn start(at: usize, name: String, entry: ShelfEntry) -> Self {
        Self {
            first: at,
            name,
            authors: entry.author_keys(),
            entries: vec![entry],
            by_hand: false,
        }
    }

    fn accepts(&self, authors: &BTreeSet<String>) -> bool {
        self.authors.is_empty()
            || authors.is_empty()
            || !self.authors.is_disjoint(authors)
    }

    fn add(&mut self, at: usize, entry: ShelfEntry) {
        self.first = self.first.min(at);
        self.authors.extend(entry.author_keys());
        self.entries.push(entry);
    }

    fn finish(self, bundled: fn(Bundle) -> ShelfGroup) -> Option<ShelfGroup> {
        let mut entries = self.entries;
        if entries.len() == 1 {
            return entries.pop().map(ShelfGroup::Single);
        }
        entries.sort_by_cached_key(ShelfEntry::reading_order);
        Some(bundled(Bundle {
            name: self.name,
            entries,
            by_hand: self.by_hand,
        }))
    }
}

#[derive(Default)]
struct Gatherings {
    all: Vec<Gathering>,
    places: BTreeMap<String, Vec<usize>>,
    left: BTreeSet<String>,
}

impl Gatherings {
    fn put(&mut self, at: usize, entry: ShelfEntry, name: String) {
        let authors = entry.author_keys();
        let all = &self.all;
        let known = self.places.entry(normalize_text(&name)).or_default();
        let joined = known
            .iter()
            .copied()
            .find(|g| all.get(*g).is_some_and(|g| g.accepts(&authors)));
        if let Some(gathering) = joined.and_then(|g| self.all.get_mut(g)) {
            gathering.add(at, entry);
        } else {
            known.push(self.all.len());
            self.all.push(Gathering::start(at, name, entry));
        }
    }

    fn put_by_hand(&mut self, at: usize, entry: ShelfEntry, name: String) {
        let known = self.places.entry(normalize_text(&name)).or_default();
        let place = known.first().copied().unwrap_or(self.all.len());
        if let Some(gathering) = self.all.get_mut(place) {
            gathering.add(at, entry);
            gathering.by_hand = true;
        } else {
            known.push(place);
            let mut started = Gathering::start(at, name, entry);
            started.by_hand = true;
            self.all.push(started);
        }
    }

    fn alone(&mut self, at: usize, entry: ShelfEntry, by_hand: bool) {
        if by_hand {
            self.left.insert(normalize_text(entry.series().name()));
        }
        self.all.push(Gathering::start(at, String::new(), entry));
    }

    fn finish(self, bundled: fn(Bundle) -> ShelfGroup) -> Vec<ShelfGroup> {
        let left = self.left;
        let mut all = self.all;
        all.sort_by_key(|g| g.first);
        all.into_iter()
            .map(|mut g| {
                g.by_hand |= left.contains(&normalize_text(&g.name));
                g
            })
            .filter_map(|g| g.finish(bundled))
            .collect()
    }
}

fn gather(
    entries: Vec<ShelfEntry>,
    key_of: impl Fn(&ShelfEntry) -> Key,
    bundled: fn(Bundle) -> ShelfGroup,
) -> Vec<ShelfGroup> {
    let mut gatherings = Gatherings::default();
    let mut by_hand = Vec::new();
    for (at, entry) in entries.into_iter().enumerate() {
        match key_of(&entry) {
            Key::Alone => gatherings.alone(at, entry, true),
            Key::Auto(name) if name.is_empty() => {
                gatherings.alone(at, entry, false);
            }
            Key::Auto(name) => gatherings.put(at, entry, name),
            Key::Hand(name) => by_hand.push((at, entry, name)),
        }
    }
    for (at, entry, name) in by_hand {
        gatherings.put_by_hand(at, entry, name);
    }
    gatherings.finish(bundled)
}

fn series_key(entry: &ShelfEntry) -> Key {
    Key::Auto(entry.series().name().to_owned())
}

fn hand_key(hand: &HandGrouping, entry: &ShelfEntry) -> Key {
    match hand.placement_of(entry) {
        Some(Placement::Alone) => Key::Alone,
        Some(Placement::Into(name)) => Key::Hand(name.clone()),
        None => series_key(entry),
    }
}

fn author_key(entry: &ShelfEntry) -> Key {
    Key::Auto(
        entry
            .authors()
            .first()
            .map_or_else(String::new, |author| author.as_str().to_owned()),
    )
}

pub fn group_entries(
    entries: Vec<ShelfEntry>,
    grouping: Grouping,
) -> Vec<ShelfGroup> {
    group_entries_by_hand(entries, grouping, &HandGrouping::default())
}

pub fn group_entries_by_hand(
    entries: Vec<ShelfEntry>,
    grouping: Grouping,
    hand: &HandGrouping,
) -> Vec<ShelfGroup> {
    match grouping {
        Grouping::Series => {
            gather(entries, |e| hand_key(hand, e), ShelfGroup::Series)
        }
        Grouping::Author => gather(entries, author_key, ShelfGroup::Author),
        Grouping::Separate => {
            entries.into_iter().map(ShelfGroup::Single).collect()
        }
    }
}

pub fn with_missing_volumes(groups: Vec<ShelfGroup>) -> Vec<ShelfGroup> {
    groups
        .into_iter()
        .filter(|group| match group {
            ShelfGroup::Series(bundle) => !bundle.missing_volumes().is_empty(),
            ShelfGroup::Author(_) | ShelfGroup::Single(_) => false,
        })
        .collect()
}
