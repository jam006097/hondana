use hondana_domain::{Grouping, SortKey};

pub const SORT_CHOICES: [(&str, &str); 3] = [
    ("recent", "最近開いた順"),
    ("title", "書名順"),
    ("author", "著者順"),
];

pub fn sort_from_value(value: &str) -> SortKey {
    match value {
        "title" => SortKey::Title,
        "author" => SortKey::Author,
        _ => SortKey::Recent,
    }
}

pub const GROUPING_CHOICES: [(&str, &str); 3] = [
    ("series", "シリーズでまとめる"),
    ("author", "作者でまとめる"),
    ("none", "まとめない"),
];

pub fn grouping_from_value(value: &str) -> Grouping {
    match value {
        "author" => Grouping::Author,
        "none" => Grouping::Separate,
        _ => Grouping::Series,
    }
}

#[must_use]
pub fn grouping_value(grouping: Grouping) -> &'static str {
    match grouping {
        Grouping::Series => "series",
        Grouping::Author => "author",
        Grouping::Separate => "none",
    }
}

#[must_use]
pub fn sort_value(sort: SortKey) -> &'static str {
    match sort {
        SortKey::Recent => "recent",
        SortKey::Title => "title",
        SortKey::Author => "author",
    }
}

#[must_use]
pub fn choices_text(grouping: Grouping, sort: SortKey) -> String {
    format!("{},{}", grouping_value(grouping), sort_value(sort))
}

#[must_use]
pub fn remembered_choices(stored: Option<&str>) -> (Grouping, SortKey) {
    let mut parts = stored.unwrap_or_default().split(',');
    let grouping = parts.next().map(grouping_from_value);
    let sort = parts.next().map(sort_from_value);
    (grouping.unwrap_or_default(), sort.unwrap_or_default())
}
