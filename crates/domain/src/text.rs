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

const HALF_KANA: &str =
    "ｦｧｨｩｪｫｬｭｮｯｰｱｲｳｴｵｶｷｸｹｺｻｼｽｾｿﾀﾁﾂﾃﾄﾅﾆﾇﾈﾉﾊﾋﾌﾍﾎﾏﾐﾑﾒﾓﾔﾕﾖﾗﾘﾙﾚﾛﾜﾝ";
const FULL_KANA: &str = "ヲァィゥェォャュョッーアイウエオカキクケコサシスセソタチツテトナニヌネノハヒフヘホマミムメモヤユヨラリルレロワン";
const VOICED: &str = "カキクケコサシスセソタチツテトハヒフヘホ";
const HALF_VOICED: &str = "ハヒフヘホ";

fn widened(c: char) -> char {
    HALF_KANA
        .chars()
        .position(|half| half == c)
        .and_then(|at| FULL_KANA.chars().nth(at))
        .unwrap_or(c)
}

fn marked(base: char, mark: char) -> Option<char> {
    let (bases, step) = match mark {
        '\u{FF9E}' if base == 'ウ' => return Some('ヴ'),
        '\u{FF9E}' => (VOICED, 1),
        '\u{FF9F}' => (HALF_VOICED, 2),
        _ => return None,
    };
    bases
        .contains(base)
        .then(|| u32::from(base).checked_add(step))
        .flatten()
        .and_then(char::from_u32)
}

fn widen_kana(raw: &str) -> String {
    let mut out = String::new();
    for c in raw.chars().map(widened) {
        let joined = out.chars().last().and_then(|base| marked(base, c));
        if let Some(both) = joined {
            out.pop();
            out.push(both);
        } else {
            out.push(c);
        }
    }
    out
}

pub fn search_key(raw: &str) -> String {
    normalize_text(&widen_kana(raw))
        .chars()
        .map(to_hiragana)
        .collect()
}

pub fn search_words(raw: &str) -> Vec<String> {
    raw.split(char::is_whitespace)
        .map(search_key)
        .filter(|word| !word.is_empty())
        .collect()
}
