#![allow(clippy::unwrap_used)]

use hondana_adapters::desktop::{LocalScanResult, scan_results_from_json, scan_results_to_json};
use hondana_adapters::presenter::join_notices;
use hondana_domain::Store;

#[test]
fn scan_results_survive_the_trip_between_desktop_and_screen() {
    let results = vec![
        LocalScanResult {
            store: Store::Kindle,
            outcome: Ok(r#"{"format":"hondana-import"}"#.to_owned()),
        },
        LocalScanResult {
            store: Store::Kobo,
            outcome: Err("見つかりませんでした".to_owned()),
        },
    ];
    assert_eq!(
        scan_results_from_json(&scan_results_to_json(&results)).unwrap(),
        results
    );
}

#[test]
fn broken_scan_results_are_rejected() {
    assert!(scan_results_from_json("[{\"store\":\"other\"}]").is_err());
    assert!(scan_results_from_json("nope").is_err());
}

#[test]
fn notices_are_joined_into_one_line() {
    assert_eq!(
        join_notices(&["Kindleから2冊".to_owned(), "楽天Koboは見つかりません".to_owned()]),
        "Kindleから2冊。楽天Koboは見つかりません"
    );
    assert_eq!(join_notices(&[]), "");
}
