#![allow(clippy::unwrap_used)]

use hondana_domain::{
    Bundle, Grouping, NextRead, ShelfGroup, ViewQuery, group_entries,
};
use hondana_testkit::{HoldingBuilder, kindle, shelf};

fn volume(n: u32) -> HoldingBuilder {
    kindle(&format!("B{n}"), &format!("架空の旅（{n}）")).authors(&["山田"])
}

fn series(books: impl IntoIterator<Item = HoldingBuilder>) -> Bundle {
    let library = shelf(books).unwrap();
    let query = ViewQuery {
        show_samples: true,
        ..ViewQuery::default()
    };
    group_entries(library.view(&query), Grouping::Series)
        .into_iter()
        .find_map(|group| match group {
            ShelfGroup::Series(bundle) => Some(bundle),
            ShelfGroup::Single(_) | ShelfGroup::Author(_) => None,
        })
        .unwrap()
}

fn next_volume(bundle: &Bundle) -> Option<(u32, bool)> {
    bundle.next_to_read().map(|next| match next {
        NextRead::Continue(entry) => (number(entry), true),
        NextRead::Next(entry) => (number(entry), false),
    })
}

fn number(entry: &hondana_domain::ShelfEntry) -> u32 {
    entry.series().volume().unwrap().whole_number().unwrap()
}

#[test]
fn the_volume_after_the_last_opened_one_is_next() {
    let bundle = series([volume(1).recent(1), volume(2).recent(0), volume(3)]);
    assert_eq!(next_volume(&bundle), Some((3, false)));
}

#[test]
fn a_volume_read_only_partway_is_continued_first() {
    let bundle = series([volume(2).recent(0).percent(40), volume(3)]);
    assert_eq!(next_volume(&bundle), Some((2, true)));
}

#[test]
fn a_volume_read_almost_to_the_end_counts_as_finished() {
    let bundle = series([volume(2).recent(0).percent(95), volume(3)]);
    assert_eq!(next_volume(&bundle), Some((3, false)));
}

#[test]
fn a_gap_skips_to_the_next_volume_owned() {
    let bundle = series([volume(2).recent(0), volume(5), volume(4)]);
    assert_eq!(next_volume(&bundle), Some((4, false)));
}

#[test]
fn nothing_is_next_without_a_later_volume() {
    let bundle = series([volume(1), volume(2).recent(0)]);
    assert_eq!(next_volume(&bundle), None);
}

#[test]
fn nothing_is_next_before_any_volume_was_opened() {
    let bundle = series([volume(1), volume(2)]);
    assert_eq!(next_volume(&bundle), None);
}

#[test]
fn a_sample_is_not_offered_as_the_next_volume() {
    let bundle = series([volume(1).recent(0), volume(2).sample()]);
    assert_eq!(next_volume(&bundle), None);
}

#[test]
fn a_last_opened_book_without_a_number_offers_nothing() {
    let bundle = series([
        volume(1),
        volume(2),
        kindle("B9", "架空の旅 特別編").authors(&["山田"]).recent(0),
    ]);
    assert_eq!(next_volume(&bundle), None);
}

#[test]
fn a_volume_read_to_ninety_percent_counts_as_finished() {
    let bundle = series([volume(2).recent(0).percent(90), volume(3)]);
    assert_eq!(next_volume(&bundle), Some((3, false)));
    let short = series([volume(2).recent(0).percent(89), volume(3)]);
    assert_eq!(next_volume(&short), Some((2, true)));
}
