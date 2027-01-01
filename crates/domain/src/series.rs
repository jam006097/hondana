use crate::decoration::{
    BRACKETS, NAME_SEPARATORS, strip_comics_label, trailing_bracket,
    without_trial_marks,
};
use crate::numeral::{arabic, is_numeral, sign};
use crate::text::normalize_text;
use crate::text::to_halfwidth;
use crate::values::Title;
use crate::volume::Volume;

const ORDINAL: char = '第';
const NAME_TAILS: [&str; 5] = ["第", "vol.", "Vol.", "VOL.", "#"];
const SET_MARKS: [char; 7] = ['-', '~', '〜', '～', '－', '–', '全'];
const VOLUME_COUNTER: char = '巻';
const ORDINAL_COUNTERS: [char; 3] = ['話', '集', '冊'];
const LEADING_COUNTERS: [char; 4] = ['巻', '話', '集', '冊'];
const QUOTES: [(char, char); 2] = [('「', '」'), ('『', '』')];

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
            .or_else(|| closing_sign(undecorated))
            .or_else(|| leading_volume(undecorated))
            .or_else(|| ordinal_inside(undecorated))
            .or_else(|| bracketed_volume_inside(undecorated))
            .or_else(|| counted_volume_inside(undecorated))
            .or_else(|| volume_between_words(undecorated))
            .or_else(|| {
                is_comics.then(|| attached_volume(undecorated)).flatten()
            })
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

pub(crate) fn closing_volume(
    text: &str,
    is_comics: bool,
) -> Option<SeriesTitle> {
    trailing_bracket(text)
        .and_then(|(before, inside)| {
            SeriesTitle::numbered(before, Volume::from_mark(inside)?)
        })
        .or_else(|| last_word_volume(text))
        .or_else(|| closing_sign(text))
        .or_else(|| text.strip_suffix(VOLUME_COUNTER).and_then(counted))
        .or_else(|| is_comics.then(|| attached_volume(text)).flatten())
}

fn strip_trailing_brackets(title: &str) -> (&str, Option<SeriesTitle>) {
    let mut rest = title;
    while let Some((before, inside)) = trailing_bracket(rest) {
        let numbered = Volume::from_mark(inside)
            .and_then(|volume| SeriesTitle::numbered(before, volume));
        if numbered.is_some() {
            return (before, numbered);
        }
        rest = before;
    }
    (rest, None)
}

fn last_word_volume(text: &str) -> Option<SeriesTitle> {
    let (before, word) = text.rsplit_once(char::is_whitespace)?;
    SeriesTitle::numbered(before, Volume::from_mark(word)?)
}

fn closing_sign(text: &str) -> Option<SeriesTitle> {
    let number = text.chars().next_back().and_then(sign)?;
    let name = text.trim_end_matches(|c| sign(c).is_some());
    SeriesTitle::numbered(name, Volume::whole(number))
}

fn leading_volume(text: &str) -> Option<SeriesTitle> {
    let (digits, after) =
        text.strip_prefix(ORDINAL)?.split_once(LEADING_COUNTERS)?;
    let volume = Volume::from_counted_number(digits)?;
    let rest = after.trim_start_matches(|c: char| {
        c.is_whitespace() || NAME_SEPARATORS.contains(&c)
    });
    if rest == after {
        return None;
    }
    let name = QUOTES
        .iter()
        .find_map(|(open, close)| rest.strip_prefix(*open)?.split_once(*close))
        .map_or(rest, |(_, name)| name.trim_start());
    SeriesTitle::numbered(name, volume)
}

fn counted(before_counter: &str) -> Option<SeriesTitle> {
    let name = before_counter.trim_end_matches(is_numeral);
    if name.ends_with(SET_MARKS) {
        return None;
    }
    SeriesTitle::numbered(
        name,
        Volume::from_counted_number(before_counter.strip_prefix(name)?)?,
    )
}

fn counted_volume_inside(text: &str) -> Option<SeriesTitle> {
    text.match_indices(VOLUME_COUNTER)
        .find_map(|(at, _)| counted(text.get(..at)?))
}

fn ordinal_inside(text: &str) -> Option<SeriesTitle> {
    text.match_indices(ORDINAL_COUNTERS).find_map(|(at, _)| {
        let (before, digits) = text.get(..at)?.rsplit_once(ORDINAL)?;
        SeriesTitle::numbered(before, Volume::from_counted_number(digits)?)
    })
}

fn bracketed_volume_inside(text: &str) -> Option<SeriesTitle> {
    BRACKETS.iter().find_map(|(open, close)| {
        let (before, after) = text.split_once(*open)?;
        let (inside, _) = after.split_once(*close)?;
        SeriesTitle::numbered(before, Volume::from_mark(inside)?)
    })
}

fn volume_between_words(text: &str) -> Option<SeriesTitle> {
    text.match_indices(char::is_whitespace).find_map(|(at, _)| {
        let (before, after) = text.split_at_checked(at)?;
        let word = after.split_whitespace().next()?;
        SeriesTitle::numbered(
            before,
            Volume::whole(arabic(&normalize_text(word))?),
        )
    })
}

fn attached_volume(text: &str) -> Option<SeriesTitle> {
    let name = text.trim_end_matches(|c| to_halfwidth(c).is_ascii_digit());
    SeriesTitle::numbered(name, Volume::from_number(text.strip_prefix(name)?)?)
}
