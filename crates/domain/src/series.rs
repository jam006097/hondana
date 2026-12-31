use crate::text::to_halfwidth;
use crate::{Title, normalize_text};

const BRACKETS: [(char, char); 7] = [
    ('(', ')'),
    ('（', '）'),
    ('[', ']'),
    ('［', '］'),
    ('【', '】'),
    ('〈', '〉'),
    ('《', '》'),
];
const VOLUME_PREFIXES: [&str; 5] = ["第", "volume", "vol.", "vol", "#"];
const NAME_TAILS: [&str; 5] = ["第", "vol.", "Vol.", "VOL.", "#"];
const RANGE_MARKS: [char; 6] = ['-', '~', '〜', '～', '－', '–'];
const PARTS: [(&str, u32); 6] = [("上", 1), ("中", 2), ("下", 3), ("前編", 1), ("中編", 2), ("後編", 3)];
const TRIAL_WORDS: [&str; 3] = ["無料", "試し読み", "お試し"];
const COMICS_LABEL: &str = "コミックス";
const NAME_SEPARATORS: [char; 2] = [':', '：'];
const LABEL_BRACKETS: [char; 2] = [')', '）'];
const EDITION_END: char = '版';
const VOLUME_COUNTER: char = '巻';
const EPISODE_COUNTER: char = '話';
const EPISODE_PREFIX: char = '第';
const MAX_VOLUME_DIGITS: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Volume {
    whole: u32,
    fraction: u32,
}

impl Volume {
    pub fn new(whole: u32, fraction: u32) -> Self {
        Self { whole, fraction }
    }

    fn parse_number(text: &str) -> Option<Self> {
        let (whole, fraction) = text.split_once('.').unwrap_or((text, "0"));
        Some(Self::new(short_number(whole)?, short_number(fraction)?))
    }

    fn parse_mark(text: &str) -> Option<Self> {
        let normalized = normalize_text(text);
        let unprefixed = VOLUME_PREFIXES
            .iter()
            .find_map(|prefix| normalized.strip_prefix(prefix))
            .unwrap_or(&normalized);
        let mark = unprefixed.strip_suffix(VOLUME_COUNTER).unwrap_or(unprefixed);
        PARTS
            .iter()
            .find(|(word, _)| *word == mark)
            .map(|(_, order)| Self::new(*order, 0))
            .or_else(|| Self::parse_number(mark))
    }
}

fn short_number(digits: &str) -> Option<u32> {
    let is_short_number = digits.len() <= MAX_VOLUME_DIGITS && digits.chars().all(|c| c.is_ascii_digit());
    is_short_number.then(|| digits.parse().ok()).flatten()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeriesTitle {
    name: String,
    volume: Option<Volume>,
}

impl SeriesTitle {
    pub fn of(title: &Title) -> Self {
        let full = without_trial_marks(title.as_str());
        let (unbracketed, bracketed) = strip_trailing_brackets(&full);
        let (undecorated, is_comics) = strip_comics_label(unbracketed);
        bracketed
            .or_else(|| last_word_volume(undecorated))
            .or_else(|| episode_inside(undecorated))
            .or_else(|| bracketed_volume_inside(undecorated))
            .or_else(|| counted_volume_inside(undecorated))
            .or_else(|| volume_between_words(undecorated))
            .or_else(|| is_comics.then(|| attached_volume(undecorated)).flatten())
            .unwrap_or_else(|| Self {
                name: undecorated.to_owned(),
                volume: None,
            })
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn volume(&self) -> Option<Volume> {
        self.volume
    }

    fn numbered(before: &str, volume: Volume) -> Option<Self> {
        let trimmed = before.trim_end();
        let name = NAME_TAILS
            .iter()
            .find_map(|tail| trimmed.strip_suffix(tail))
            .unwrap_or(trimmed)
            .trim_end()
            .trim_end_matches(NAME_SEPARATORS)
            .trim_end();
        (!name.is_empty()).then(|| Self {
            name: name.to_owned(),
            volume: Some(volume),
        })
    }
}

fn opening_of_last(text: &str, open: char, close: char) -> Option<usize> {
    let mut depth: usize = 0;
    for (at, c) in text.char_indices().rev() {
        if c == close {
            depth = depth.saturating_add(1);
        } else if c == open {
            depth = depth.saturating_sub(1);
        }
        if depth == 0 {
            return (c == open).then_some(at);
        }
    }
    None
}

fn trailing_bracket(text: &str) -> Option<(&str, &str)> {
    BRACKETS
        .iter()
        .find_map(|(open, close)| {
            let (before, group) = text.split_at_checked(opening_of_last(text, *open, *close)?)?;
            Some((before, group.strip_prefix(*open)?.strip_suffix(*close)?))
        })
        .map(|(before, inside)| (before.trim_end(), inside))
        .filter(|(before, _)| !before.is_empty())
}

fn trial_mark(text: &str) -> Option<(&str, &str)> {
    BRACKETS.iter().find_map(|(open, close)| {
        text.match_indices(*open).find_map(|(at, _)| {
            let (before, group) = text.split_at_checked(at)?;
            let (inside, after) = group.split_once(*close)?;
            TRIAL_WORDS
                .iter()
                .any(|word| inside.contains(word))
                .then_some((before, after))
        })
    })
}

fn without_trial_marks(title: &str) -> String {
    let mut rest = title.to_owned();
    while let Some((before, after)) = trial_mark(&rest) {
        rest = format!("{before}{after}");
    }
    let kept = rest.trim();
    if kept.is_empty() {
        title.to_owned()
    } else {
        kept.to_owned()
    }
}

fn strip_comics_label(text: &str) -> (&str, bool) {
    text.rsplit_once(char::is_whitespace)
        .filter(|(_, word)| word.ends_with(COMICS_LABEL))
        .map_or((text, false), |(before, _)| {
            (before.trim_end().trim_end_matches(NAME_SEPARATORS).trim_end(), true)
        })
}

fn attached_volume(text: &str) -> Option<SeriesTitle> {
    let name = text.trim_end_matches(|c| to_halfwidth(c).is_ascii_digit());
    let digits = normalize_text(text.strip_prefix(name)?);
    SeriesTitle::numbered(name, Volume::parse_number(&digits)?)
}

fn volume_between_words(text: &str) -> Option<SeriesTitle> {
    text.match_indices(char::is_whitespace).find_map(|(at, _)| {
        let (before, after) = text.split_at_checked(at)?;
        let word = after.split_whitespace().next()?;
        SeriesTitle::numbered(before, Volume::new(short_number(&normalize_text(word))?, 0))
    })
}

fn is_label(inside: &str) -> bool {
    !inside.ends_with(EDITION_END) && !inside.chars().any(|c| to_halfwidth(c).is_ascii_digit())
}

fn strip_labels(title: &str) -> (&str, bool) {
    let mut rest = title;
    while let Some((before, _)) =
        trailing_bracket(rest).filter(|(_, inside)| rest.ends_with(LABEL_BRACKETS) && is_label(inside))
    {
        rest = before;
    }
    strip_comics_label(rest)
}

fn final_volume(text: &str, is_comics: bool) -> Option<SeriesTitle> {
    trailing_bracket(text)
        .and_then(|(before, inside)| SeriesTitle::numbered(before, Volume::parse_mark(inside)?))
        .or_else(|| last_word_volume(text))
        .or_else(|| {
            text.ends_with(VOLUME_COUNTER)
                .then(|| counted_volume_inside(text))
                .flatten()
        })
        .or_else(|| is_comics.then(|| attached_volume(text)).flatten())
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct BookName {
    name: String,
    volume: Option<Volume>,
}

impl BookName {
    pub(crate) fn of(title: &Title) -> Self {
        let (unlabelled, is_comics) = strip_labels(title.as_str());
        final_volume(unlabelled, is_comics).map_or_else(
            || Self {
                name: normalize_text(unlabelled),
                volume: None,
            },
            |series| Self {
                name: normalize_text(series.name()),
                volume: series.volume(),
            },
        )
    }
}

fn strip_trailing_brackets(title: &str) -> (&str, Option<SeriesTitle>) {
    let mut rest = title;
    while let Some((before, inside)) = trailing_bracket(rest) {
        let numbered = Volume::parse_mark(inside).and_then(|volume| SeriesTitle::numbered(before, volume));
        if numbered.is_some() {
            return (before, numbered);
        }
        rest = before;
    }
    (rest, None)
}

fn last_word_volume(text: &str) -> Option<SeriesTitle> {
    let (before, word) = text.rsplit_once(char::is_whitespace)?;
    SeriesTitle::numbered(before, Volume::parse_mark(word)?)
}

fn bracketed_volume_inside(text: &str) -> Option<SeriesTitle> {
    BRACKETS.iter().find_map(|(open, close)| {
        let (before, after) = text.split_once(*open)?;
        let (inside, _) = after.split_once(*close)?;
        SeriesTitle::numbered(before, Volume::parse_mark(inside)?)
    })
}

fn episode_inside(text: &str) -> Option<SeriesTitle> {
    text.match_indices(EPISODE_COUNTER).find_map(|(at, _)| {
        let (before, digits) = text.get(..at)?.rsplit_once(EPISODE_PREFIX)?;
        SeriesTitle::numbered(before, Volume::parse_number(&normalize_text(digits))?)
    })
}

fn counted_volume_inside(text: &str) -> Option<SeriesTitle> {
    text.match_indices(VOLUME_COUNTER).find_map(|(at, _)| {
        let counted = text.get(..at)?;
        let before = counted.trim_end_matches(|c| to_halfwidth(c).is_ascii_digit());
        let digits = normalize_text(counted.strip_prefix(before)?);
        if before.ends_with(RANGE_MARKS) {
            return None;
        }
        SeriesTitle::numbered(before, Volume::parse_number(&digits)?)
    })
}
