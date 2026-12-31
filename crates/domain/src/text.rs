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
