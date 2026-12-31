use hondana_domain::{Grouping, SortKey, Store};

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

pub fn store_from_value(value: &str) -> Option<Store> {
    Store::ALL
        .into_iter()
        .find(|store| store_value(*store) == value)
}

pub(super) fn store_value(store: Store) -> &'static str {
    match store {
        Store::Kindle => "kindle",
        Store::Kobo => "kobo",
        Store::Honto => "honto",
    }
}
