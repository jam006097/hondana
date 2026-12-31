use crate::text::to_halfwidth;

const KANJI_DIGITS: [(char, u32); 14] = [
    ('〇', 0),
    ('零', 0),
    ('一', 1),
    ('二', 2),
    ('三', 3),
    ('四', 4),
    ('五', 5),
    ('六', 6),
    ('七', 7),
    ('八', 8),
    ('九', 9),
    ('壱', 1),
    ('弐', 2),
    ('参', 3),
];
const TEN: char = '十';
const HUNDRED: char = '百';
const SIGN_RANGES: [(char, char); 3] = [('Ⅰ', 'Ⅻ'), ('ⅰ', 'ⅻ'), ('①', '⑳')];
const MAX_DIGITS: usize = 3;

pub(crate) fn is_numeral(c: char) -> bool {
    to_halfwidth(c).is_ascii_digit()
        || c == TEN
        || c == HUNDRED
        || kanji_digit(c).is_some()
}

pub(crate) fn arabic(text: &str) -> Option<u32> {
    let is_short_number =
        text.len() <= MAX_DIGITS && text.chars().all(|c| c.is_ascii_digit());
    is_short_number.then(|| text.parse().ok()).flatten()
}

pub(crate) fn sign(c: char) -> Option<u32> {
    SIGN_RANGES
        .iter()
        .find(|(first, last)| (*first..=*last).contains(&c))
        .and_then(|(first, _)| {
            u32::from(c).checked_sub(u32::from(*first))?.checked_add(1)
        })
}

pub(crate) fn number(text: &str) -> Option<u32> {
    arabic(text)
        .or_else(|| kanji(text))
        .or_else(|| only_char(text).and_then(sign))
}

pub(crate) fn kanji_side_by_side(text: &str) -> Option<u32> {
    let digits = text
        .chars()
        .map(|c| kanji_digit(c).and_then(|digit| char::from_digit(digit, 10)))
        .collect::<Option<String>>()?;
    arabic(&digits)
}

fn only_char(text: &str) -> Option<char> {
    let mut chars = text.chars();
    chars.next().filter(|_| chars.next().is_none())
}

fn kanji_digit(c: char) -> Option<u32> {
    KANJI_DIGITS
        .iter()
        .find(|(digit, _)| *digit == c)
        .map(|(_, value)| *value)
}

fn single_kanji(text: &str) -> Option<u32> {
    only_char(text).and_then(kanji_digit)
}

fn place(text: &str, unit: char, worth: u32) -> Option<(u32, &str)> {
    let Some((count, rest)) = text.split_once(unit) else {
        return Some((0, text));
    };
    let times = if count.is_empty() {
        1
    } else {
        single_kanji(count)?
    };
    Some((times.saturating_mul(worth), rest))
}

fn kanji(text: &str) -> Option<u32> {
    let (hundreds, below_hundred) = place(text, HUNDRED, 100)?;
    let (tens, ones) = place(below_hundred, TEN, 10)?;
    let rounded = hundreds.saturating_add(tens);
    if ones.is_empty() && rounded > 0 {
        return Some(rounded);
    }
    single_kanji(ones).map(|digit| rounded.saturating_add(digit))
}
