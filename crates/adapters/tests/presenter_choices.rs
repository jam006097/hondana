#![allow(clippy::unwrap_used)]

use hondana_adapters::presenter::{sort_from_value, store_from_value};
use hondana_domain::{SortKey, Store};

#[test]
fn select_values_map_to_query_parts() {
    assert_eq!(sort_from_value("author"), SortKey::Author);
    assert_eq!(sort_from_value("title"), SortKey::Title);
    assert_eq!(sort_from_value("anything"), SortKey::Recent);
    assert_eq!(store_from_value("kindle"), Some(Store::Kindle));
    assert_eq!(store_from_value("kobo"), Some(Store::Kobo));
    assert_eq!(store_from_value("all"), None);
}

#[test]
fn grouping_choices_map_to_groupings_and_start_with_the_default() {
    use hondana_adapters::presenter::{GROUPING_CHOICES, grouping_from_value};
    use hondana_domain::Grouping;
    let chosen: Vec<(Grouping, &str)> = GROUPING_CHOICES
        .iter()
        .map(|(value, label)| (grouping_from_value(value), *label))
        .collect();
    assert_eq!(
        chosen,
        vec![
            (Grouping::Series, "シリーズでまとめる"),
            (Grouping::Author, "作者でまとめる"),
            (Grouping::Separate, "まとめない"),
        ]
    );
    assert_eq!(grouping_from_value("anything"), Grouping::default());
}

#[test]
fn sort_choices_start_with_recently_opened() {
    use hondana_adapters::presenter::SORT_CHOICES;
    assert_eq!(SORT_CHOICES.first(), Some(&("recent", "最近開いた順")));
    for (value, _) in SORT_CHOICES {
        assert_eq!(
            sort_from_value(value) == SortKey::default(),
            value == "recent"
        );
    }
}
