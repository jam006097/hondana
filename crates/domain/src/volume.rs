use crate::numeral::{arabic, kanji_side_by_side, number};
use crate::text::normalize_text;

const PREFIXES: [&str; 12] = [
    "第", "volume", "vol.", "vol", "#", "巻の", "巻ノ", "巻之", "巻", "其の",
    "其ノ", "その",
];
const COUNTERS: [char; 3] = ['巻', '集', '冊'];
const PARTS: [(&str, u32); 6] = [
    ("上", 1),
    ("中", 2),
    ("下", 3),
    ("前編", 1),
    ("中編", 2),
    ("後編", 3),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Volume {
    whole: u32,
    fraction: u32,
}

impl Volume {
    pub fn new(whole: u32, fraction: u32) -> Self {
        Self { whole, fraction }
    }

    pub fn whole_number(self) -> Option<u32> {
        (self.fraction == 0).then_some(self.whole)
    }

    pub(crate) fn whole(number: u32) -> Self {
        Self::new(number, 0)
    }

    pub(crate) fn from_number(text: &str) -> Option<Self> {
        let normalized = normalize_text(text);
        if let Some((whole, fraction)) = normalized.split_once('.') {
            return Some(Self::new(arabic(whole)?, arabic(fraction)?));
        }
        number(&normalized).map(Self::whole)
    }

    pub(crate) fn from_counted_number(text: &str) -> Option<Self> {
        Self::from_number(text)
            .or_else(|| kanji_side_by_side(text).map(Self::whole))
    }

    pub(crate) fn from_mark(text: &str) -> Option<Self> {
        let normalized = normalize_text(text);
        let uncounted =
            normalized.strip_suffix(COUNTERS).unwrap_or(&normalized);
        let unprefixed = PREFIXES
            .iter()
            .find_map(|prefix| uncounted.strip_prefix(prefix))
            .unwrap_or(uncounted);
        part(uncounted).or_else(|| {
            if unprefixed == normalized {
                Self::from_number(unprefixed)
            } else {
                Self::from_counted_number(unprefixed)
            }
        })
    }
}

fn part(word: &str) -> Option<Volume> {
    PARTS
        .iter()
        .find(|(name, _)| *name == word)
        .map(|(_, order)| Volume::whole(*order))
}
