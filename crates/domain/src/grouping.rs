use std::collections::{BTreeMap, BTreeSet};

use crate::holding::Store;
use crate::shelf::ShelfEntry;
use crate::text::normalize_text;
use crate::values::Author;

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
}

impl Bundle {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn entries(&self) -> &[ShelfEntry] {
        &self.entries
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

struct Gathering {
    name: String,
    authors: BTreeSet<String>,
    entries: Vec<ShelfEntry>,
}

impl Gathering {
    fn start(name: String, entry: ShelfEntry) -> Self {
        Self {
            name,
            authors: entry.author_keys(),
            entries: vec![entry],
        }
    }

    fn accepts(&self, authors: &BTreeSet<String>) -> bool {
        self.authors.is_empty()
            || authors.is_empty()
            || !self.authors.is_disjoint(authors)
    }

    fn add(&mut self, entry: ShelfEntry) {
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
        }))
    }
}

fn gather(
    entries: Vec<ShelfEntry>,
    name_of: fn(&ShelfEntry) -> Option<String>,
    bundled: fn(Bundle) -> ShelfGroup,
) -> Vec<ShelfGroup> {
    let mut gatherings: Vec<Gathering> = Vec::new();
    let mut places: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for entry in entries {
        let place = gatherings.len();
        let Some(name) = name_of(&entry) else {
            gatherings.push(Gathering::start(String::new(), entry));
            continue;
        };
        let authors = entry.author_keys();
        let known = places.entry(normalize_text(&name)).or_default();
        let joined = known.iter().copied().find(|at| {
            gatherings.get(*at).is_some_and(|g| g.accepts(&authors))
        });
        if let Some(gathering) = joined.and_then(|at| gatherings.get_mut(at)) {
            gathering.add(entry);
        } else {
            known.push(place);
            gatherings.push(Gathering::start(name, entry));
        }
    }
    gatherings
        .into_iter()
        .filter_map(|g| g.finish(bundled))
        .collect()
}

fn first_author(entry: &ShelfEntry) -> Option<String> {
    entry
        .authors()
        .first()
        .map(Author::as_str)
        .map(str::to_owned)
}

pub fn group_entries(
    entries: Vec<ShelfEntry>,
    grouping: Grouping,
) -> Vec<ShelfGroup> {
    match grouping {
        Grouping::Series => gather(
            entries,
            |entry| Some(entry.series().name().to_owned()),
            ShelfGroup::Series,
        ),
        Grouping::Author => gather(entries, first_author, ShelfGroup::Author),
        Grouping::Separate => {
            entries.into_iter().map(ShelfGroup::Single).collect()
        }
    }
}
