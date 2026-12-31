#![allow(clippy::unwrap_used)]

use hondana_adapters::desktop::{
    PROBE_SCRIPT, Probe, library_page_url, read_probe, store_code,
    store_collector, store_window_label,
};
use hondana_adapters::{ImportError, parse_from_store};
use hondana_domain::Store;

#[test]
fn each_store_has_its_own_login_window() {
    assert_eq!(store_window_label(Store::Kindle), "store-kindle");
    assert_eq!(store_window_label(Store::Kobo), "store-kobo");
}

#[test]
fn login_windows_start_at_the_official_library_pages() {
    assert_eq!(
        library_page_url(Store::Kindle),
        "https://read.amazon.co.jp/kindle-library"
    );
    assert_eq!(
        library_page_url(Store::Kobo),
        "https://books.rakuten.co.jp/e-book/kobo/library/"
    );
}

#[test]
fn store_codes_match_the_import_format() {
    assert_eq!(store_code(Store::Kindle), "kindle");
    assert_eq!(store_code(Store::Kobo), "kobo");
}

#[test]
fn the_probe_asks_for_the_function_the_collector_installs() {
    assert!(PROBE_SCRIPT.contains("window.__hondanaDesktopProbe()"));
    assert!(
        PROBE_SCRIPT
            .contains("typeof window.__hondanaDesktopProbe==='function'")
    );
}

#[test]
fn a_finished_probe_hands_over_the_payload() {
    let raw =
        serde_json::to_string(r#"{"state":"done","payload":"{\"items\":[]}"}"#)
            .unwrap();
    assert_eq!(read_probe(&raw), Probe::Done(r#"{"items":[]}"#.to_owned()));
}

#[test]
fn a_failed_probe_hands_over_the_message() {
    let raw = serde_json::to_string(
        r#"{"state":"failed","message":"取り込めませんでした"}"#,
    )
    .unwrap();
    assert_eq!(
        read_probe(&raw),
        Probe::Failed("取り込めませんでした".to_owned())
    );
}

#[test]
fn anything_else_means_keep_waiting() {
    for raw in [
        "",
        "null",
        "not json",
        "42",
        &serde_json::to_string(r#"{"state":"running"}"#).unwrap(),
        &serde_json::to_string("not json").unwrap(),
        &serde_json::to_string(r#"{"state":"done"}"#).unwrap(),
        &serde_json::to_string(r#"{"state":"failed"}"#).unwrap(),
    ] {
        assert_eq!(read_probe(raw), Probe::Waiting, "{raw}");
    }
}

#[test]
fn a_list_from_a_login_window_must_belong_to_that_store() {
    let kobo =
        r#"{"format":"hondana-import","version":1,"store":"kobo","items":[]}"#;
    assert_eq!(
        parse_from_store(Store::Kindle, kobo),
        Err(ImportError::OriginMismatch)
    );
    assert_eq!(
        parse_from_store(Store::Kobo, kobo).unwrap().store,
        Store::Kobo
    );
    assert_eq!(
        parse_from_store(Store::Kobo, "nope"),
        Err(ImportError::InvalidJson)
    );
}

#[test]
fn each_store_collector_asks_only_its_own_store() {
    let lists = [
        (Store::Kindle, "/kindle-library/search"),
        (Store::Kobo, "/e-book/kobo/library"),
        (Store::Honto, "/my/shelf.html"),
    ];
    for (store, _) in lists {
        let collector = store_collector(store);
        assert!(collector.contains("__hondanaDesktopProbe"));
        for (other, path) in lists {
            assert_eq!(collector.contains(path), other == store, "{path}");
        }
    }
}

fn page(origin: &str, ready: &str) -> String {
    serde_json::to_string(
        &serde_json::json!({ "origin": origin, "ready": ready }).to_string(),
    )
    .unwrap()
}

#[test]
fn the_store_page_is_ready_once_loaded_on_the_store_origin() {
    use hondana_adapters::desktop::{PageState, read_page_state};
    assert_eq!(
        read_page_state(
            Store::Kindle,
            &page("https://read.amazon.co.jp", "complete")
        ),
        PageState::Ready
    );
    assert_eq!(
        read_page_state(
            Store::Kobo,
            &page("https://books.rakuten.co.jp", "complete")
        ),
        PageState::Ready
    );
}

#[test]
fn a_store_page_still_loading_is_not_ready() {
    use hondana_adapters::desktop::{PageState, read_page_state};
    assert_eq!(
        read_page_state(
            Store::Kindle,
            &page("https://read.amazon.co.jp", "interactive")
        ),
        PageState::Loading
    );
    assert_eq!(
        read_page_state(Store::Kindle, "not json"),
        PageState::Loading
    );
    assert_eq!(read_page_state(Store::Kindle, ""), PageState::Loading);
}

#[test]
fn a_page_that_never_opened_is_not_taken_for_a_sign_in_page() {
    use hondana_adapters::desktop::{PageState, read_page_state};
    let offline = page("null", "complete");
    assert_eq!(read_page_state(Store::Kindle, &offline), PageState::Loading);
}

#[test]
fn a_sign_in_page_or_another_store_means_the_page_is_elsewhere() {
    use hondana_adapters::desktop::{PageState, read_page_state};
    assert_eq!(
        read_page_state(
            Store::Kindle,
            &page("https://www.amazon.co.jp", "complete")
        ),
        PageState::Elsewhere
    );
    assert_eq!(
        read_page_state(
            Store::Kindle,
            &page("https://books.rakuten.co.jp", "complete")
        ),
        PageState::Elsewhere
    );
}

#[test]
fn the_page_reports_its_own_origin_and_loading_state() {
    use hondana_adapters::desktop::PAGE_STATE_SCRIPT;
    assert_eq!(
        PAGE_STATE_SCRIPT,
        "JSON.stringify({origin:location.origin,ready:document.readyState})"
    );
}

#[test]
fn a_reply_of_an_unknown_shape_is_told_from_other_failures() {
    use hondana_adapters::desktop::{UNREADABLE_REPLY, is_unreadable_reply};
    for store in [Store::Kindle, Store::Kobo] {
        assert!(store_collector(store).contains(UNREADABLE_REPLY));
    }
    let failed = "取り込めませんでした: Kindleの返事を読めませんでした";
    assert!(is_unreadable_reply(failed));
    assert!(!is_unreadable_reply("ログインしてください"));
}
