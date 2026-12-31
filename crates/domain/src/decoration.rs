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
            (before.trim_end().trim_end_matches(NAME_SEPARATORS).trim_end(), true)
        })
}

fn is_label(inside: &str) -> bool {
    !inside.ends_with(EDITION_END) && !inside.chars().any(|c| to_halfwidth(c).is_ascii_digit())
}

pub(crate) fn strip_labels(title: &str) -> (&str, bool) {
    let mut rest = title;
    while let Some((before, _)) =
        trailing_bracket(rest).filter(|(_, inside)| rest.ends_with(LABEL_BRACKETS) && is_label(inside))
    {
        rest = before;
    }
    strip_comics_label(rest)
}
