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

#[test]
fn remembered_choices_come_back_as_they_were_saved() {
    use hondana_adapters::presenter::{choices_text, remembered_choices};
    use hondana_domain::Grouping;
    for grouping in [Grouping::Series, Grouping::Author, Grouping::Separate] {
        for sort in [SortKey::Recent, SortKey::Title, SortKey::Author] {
            let text = choices_text(grouping, sort);
            assert_eq!(remembered_choices(Some(&text)), (grouping, sort));
        }
    }
    assert_eq!(
        choices_text(Grouping::Author, SortKey::Title),
        "author,title"
    );
}

#[test]
fn missing_or_broken_choices_fall_back_to_the_first_ones() {
    use hondana_adapters::presenter::remembered_choices;
    use hondana_domain::Grouping;
    let first = (Grouping::Series, SortKey::Recent);
    for stored in [None, Some(""), Some("%%%"), Some("{\"x\":1}"), Some(",,,")]
    {
        assert_eq!(remembered_choices(stored), first, "{stored:?}");
    }
    assert_eq!(
        remembered_choices(Some("none,unknown")),
        (Grouping::Separate, SortKey::Recent)
    );
    assert_eq!(
        remembered_choices(Some("unknown,author")),
        (Grouping::Series, SortKey::Author)
    );
}

#[test]
fn each_choice_has_the_value_its_menu_uses() {
    use hondana_adapters::presenter::{
        GROUPING_CHOICES, grouping_from_value, grouping_value, sort_value,
    };
    for (value, _) in GROUPING_CHOICES {
        assert_eq!(grouping_value(grouping_from_value(value)), value);
    }
    for (value, _) in hondana_adapters::presenter::SORT_CHOICES {
        assert_eq!(sort_value(sort_from_value(value)), value);
    }
}
