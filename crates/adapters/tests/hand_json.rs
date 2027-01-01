#![allow(clippy::unwrap_used)]

use hondana_adapters::{hand_from_json, hand_to_json};
use hondana_domain::{HandGrouping, Placement, Store, StoreItemId};

fn book(store: Store, id: &str) -> (Store, StoreItemId) {
    (store, StoreItemId::parse(id).unwrap())
}

fn sample() -> HandGrouping {
    let mut hand = HandGrouping::default();
    hand.place([book(Store::Kindle, "B1")], &Placement::Alone);
    let into = Placement::Into(String::from("架空の旅"));
    hand.place([book(Store::Kobo, "k2"), book(Store::Honto, "7")], &into);
    hand
}

#[test]
fn hand_changes_come_back_as_they_were_kept() {
    assert_eq!(hand_from_json(&hand_to_json(&sample())), sample());
}

#[test]
fn kept_hand_changes_hold_only_store_ids_and_names() {
    let json = hand_to_json(&sample());
    assert_eq!(
        json,
        concat!(
            r#"{"version":1,"placed":["#,
            r#"{"store":"kindle","id":"B1"},"#,
            r#"{"store":"kobo","id":"k2","into":"架空の旅"},"#,
            r#"{"store":"honto","id":"7","into":"架空の旅"}]}"#
        )
    );
}

#[test]
fn a_broken_or_unknown_record_means_no_hand_changes() {
    for broken in ["", "{", r#"{"version":2,"placed":[]}"#, "[]"] {
        assert!(hand_from_json(broken).is_empty(), "{broken}");
    }
}

#[test]
fn an_entry_for_an_unknown_store_is_left_out() {
    let json = concat!(
        r#"{"version":1,"placed":["#,
        r#"{"store":"paper","id":"B1"},"#,
        r#"{"store":"kindle","id":""},"#,
        r#"{"store":"kindle","id":"B2"}]}"#
    );
    let mut alone = HandGrouping::default();
    alone.place([book(Store::Kindle, "B2")], &Placement::Alone);
    assert_eq!(hand_from_json(json), alone);
}
