use crate::text::to_halfwidth;

pub(crate) const BRACKETS: [(char, char); 7] = [
    ('(', ')'),
    ('（', '）'),
    ('[', ']'),
    ('［', '］'),
    ('【', '】'),
    ('〈', '〉'),
    ('《', '》'),
];
const TRIAL_WORDS: [&str; 3] = ["無料", "試し読み", "お試し"];
const SAMPLE_WORDS: [&str; 6] = [
    "お試し読み",
    "試し読み",
    "立ち読み",
    "お試し",
    "サンプル",
    "無料",
];
const WORDS_BESIDE_A_SAMPLE_WORD: [&str; 8] =
    ["期間限定", "増量", "特別", "電子", "まで", "版", "巻", "分"];
const SAMPLE_OPENINGS: [&str; 3] =
    ["無料試し読み版", "無料お試し版", "試し読み版"];
const SAMPLE_ENDINGS: [&str; 6] = [
    "無料試し読み版",
    "無料お試し版",
    "試し読み版",
    "お試し版",
    "立ち読み版",
    "サンプル版",
];
const QUOTES: (char, char) = ('「', '」');
const COMICS_LABEL: &str = "コミックス";
pub(crate) const NAME_SEPARATORS: [char; 2] = [':', '：'];
const LABEL_BRACKETS: [char; 2] = [')', '）'];
const EDITION_END: char = '版';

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

pub(crate) fn trailing_bracket(text: &str) -> Option<(&str, &str)> {
    BRACKETS
        .iter()
        .find_map(|(open, close)| {
            let (before, group) =
                text.split_at_checked(opening_of_last(text, *open, *close)?)?;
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

fn names_a_sample(inside: &str) -> bool {
    let mark: String = inside.chars().filter(|c| !c.is_whitespace()).collect();
    let beside = SAMPLE_WORDS
        .iter()
        .fold(mark.clone(), |rest, word| rest.replace(word, ""));
    let unexplained = WORDS_BESIDE_A_SAMPLE_WORD
        .iter()
        .fold(beside.clone(), |rest, word| rest.replace(word, ""));
    beside != mark && unexplained.chars().all(is_part_of_a_date)
}

fn is_part_of_a_date(c: char) -> bool {
    c.is_numeric() || "年月日/／".contains(c)
}

fn without_one_sample_mark(title: &str) -> Option<String> {
    let bracketed = BRACKETS.iter().find_map(|(open, close)| {
        title.match_indices(*open).find_map(|(at, _)| {
            let (before, group) = title.split_at_checked(at)?;
            let (inside, after) =
                group.strip_prefix(*open)?.split_once(*close)?;
            names_a_sample(inside).then(|| format!("{before}{after}"))
        })
    });
    bracketed
        .or_else(|| {
            SAMPLE_OPENINGS
                .iter()
                .find_map(|mark| title.strip_prefix(mark))
                .map(str::to_owned)
        })
        .or_else(|| {
            SAMPLE_ENDINGS
                .iter()
                .find_map(|mark| title.strip_suffix(mark))
                .map(str::to_owned)
        })
        .map(|rest| rest.trim().to_owned())
}

pub(crate) fn full_version_title(title: &str) -> Option<String> {
    let mut rest = without_one_sample_mark(title.trim())?;
    while let Some(shorter) = without_one_sample_mark(&rest) {
        rest = shorter;
    }
    let unquoted = rest
        .strip_prefix(QUOTES.0)
        .and_then(|inside| inside.strip_suffix(QUOTES.1))
        .map(str::to_owned);
    Some(unquoted.unwrap_or(rest))
}

pub(crate) fn without_trial_marks(title: &str) -> String {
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

pub(crate) fn strip_comics_label(text: &str) -> (&str, bool) {
    text.rsplit_once(char::is_whitespace)
        .filter(|(_, word)| word.ends_with(COMICS_LABEL))
        .map_or((text, false), |(before, _)| {
            (
                before
                    .trim_end()
                    .trim_end_matches(NAME_SEPARATORS)
                    .trim_end(),
                true,
            )
        })
}

fn is_label(inside: &str) -> bool {
    !inside.ends_with(EDITION_END)
        && !inside.chars().any(|c| to_halfwidth(c).is_ascii_digit())
}

pub(crate) fn strip_labels(title: &str) -> (&str, bool) {
    let mut rest = title;
    while let Some((before, _)) =
        trailing_bracket(rest).filter(|(_, inside)| {
            rest.ends_with(LABEL_BRACKETS) && is_label(inside)
        })
    {
        rest = before;
    }
    strip_comics_label(rest)
}
