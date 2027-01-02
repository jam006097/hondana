const FULLWIDTH_START: u32 = 0xFF01;
const FULLWIDTH_END: u32 = 0xFF5E;
const FULLWIDTH_OFFSET: u32 = 0xFEE0;

pub(crate) fn to_halfwidth(c: char) -> char {
    let code = u32::from(c);
    if (FULLWIDTH_START..=FULLWIDTH_END).contains(&code) {
        code.checked_sub(FULLWIDTH_OFFSET)
            .and_then(char::from_u32)
            .unwrap_or(c)
    } else {
        c
    }
}

fn to_common_mark(c: char) -> char {
    match c {
        '〜' => '~',
        'ー' | '―' | '—' | '–' | '−' | '‐' => '-',
        other => other,
    }
}

pub fn normalize_text(raw: &str) -> String {
    raw.chars()
        .map(to_halfwidth)
        .map(to_common_mark)
        .filter(|c| !c.is_whitespace())
        .flat_map(char::to_lowercase)
        .collect()
}

const KATAKANA_TO_HIRAGANA: u32 = 0x60;

fn to_hiragana(c: char) -> char {
    if ('\u{30A1}'..='\u{30F6}').contains(&c) {
        u32::from(c)
            .checked_sub(KATAKANA_TO_HIRAGANA)
            .and_then(char::from_u32)
            .unwrap_or(c)
    } else {
        c
    }
}

pub fn search_key(raw: &str) -> String {
    normalize_text(raw).chars().map(to_hiragana).collect()
}

pub fn search_words(raw: &str) -> Vec<String> {
    raw.split(char::is_whitespace)
        .map(search_key)
        .filter(|word| !word.is_empty())
        .collect()
}
