#![allow(clippy::unwrap_used)]

use hondana_adapters::desktop::{
    CollectError, CollectWait, LibraryWait, MAX_PAGE_CHECKS, MAX_PROBES,
    POLL_INTERVAL, PageState, Probe, Step, parse_store_code, store_code,
    store_page_shown,
};
use hondana_domain::Store;

fn run_library(states: impl IntoIterator<Item = PageState>) -> Vec<Step<()>> {
    let mut wait = LibraryWait::new(Store::Kindle);
    states
        .into_iter()
        .map(|state| wait.observe(state))
        .collect()
}

#[test]
fn a_loaded_library_page_lets_reading_start_at_once() {
    assert_eq!(run_library([PageState::Ready]), vec![Step::Proceed(())]);
}

#[test]
fn a_loading_page_is_waited_for() {
    assert_eq!(
        run_library([PageState::Loading, PageState::Loading, PageState::Ready]),
        vec![Step::KeepWaiting, Step::KeepWaiting, Step::Proceed(())]
    );
}

#[test]
fn a_sign_in_page_that_stays_up_asks_to_log_in() {
    let steps = run_library(std::iter::repeat_n(PageState::Elsewhere, 10));
    assert!(steps[..9].iter().all(|s| *s == Step::KeepWaiting));
    assert_eq!(
        steps[9],
        Step::Stop(CollectError::LoginNeeded(Store::Kindle))
    );
}

#[test]
fn a_redirect_through_another_page_does_not_count_as_needing_login() {
    let mut states: Vec<PageState> =
        std::iter::repeat_n(PageState::Elsewhere, 9).collect();
    states.push(PageState::Loading);
    states.extend(std::iter::repeat_n(PageState::Elsewhere, 9));
    assert!(run_library(states).iter().all(|s| *s == Step::KeepWaiting));
}

#[test]
fn a_page_gets_twenty_seconds_and_a_shelf_five_minutes() {
    assert_eq!((POLL_INTERVAL * MAX_PAGE_CHECKS).as_secs(), 20);
    assert_eq!((POLL_INTERVAL * MAX_PROBES).as_secs(), 300);
}

#[test]
fn a_page_that_never_finishes_loading_gives_up() {
    let steps = run_library(std::iter::repeat_n(
        PageState::Loading,
        usize::try_from(MAX_PAGE_CHECKS).unwrap(),
    ));
    assert_eq!(steps.last(), Some(&Step::Stop(CollectError::PAGE_TOO_SLOW)));
    assert!(
        steps[..steps.len() - 1]
            .iter()
            .all(|s| *s == Step::KeepWaiting)
    );
}

#[test]
fn a_finished_collection_hands_over_the_list() {
    let mut wait = CollectWait::new(Store::Honto);
    assert_eq!(wait.observe(Probe::Waiting), Step::KeepWaiting);
    assert_eq!(
        wait.observe(Probe::Done("{}".to_owned())),
        Step::Proceed("{}".to_owned())
    );
}

#[test]
fn a_failure_on_the_page_is_passed_on() {
    let mut wait = CollectWait::new(Store::Honto);
    assert_eq!(
        wait.observe(Probe::Failed(
            "取り込めませんでした: HTTP 401".to_owned()
        )),
        Step::Stop(CollectError::OnPage(
            "取り込めませんでした: HTTP 401".to_owned()
        ))
    );
}

#[test]
fn a_collection_that_never_finishes_gives_up() {
    let mut wait = CollectWait::new(Store::Honto);
    let steps: Vec<Step<String>> = (0..MAX_PROBES)
        .map(|_| wait.observe(Probe::Waiting))
        .collect();
    assert_eq!(steps.last(), Some(&Step::Stop(CollectError::TOO_SLOW)));
    assert!(
        steps[..steps.len() - 1]
            .iter()
            .all(|s| *s == Step::KeepWaiting)
    );
}

#[test]
fn only_the_store_codes_are_accepted() {
    for store in Store::ALL {
        assert_eq!(parse_store_code(store_code(store)), Ok(store));
    }
    assert_eq!(parse_store_code("other"), Err(CollectError::UNKNOWN_STORE));
}

#[test]
fn the_window_must_show_that_store() {
    let shown = |store, origin| store_page_shown(store, Some(origin), true);
    assert_eq!(shown(Store::Kindle, "https://read.amazon.co.jp"), Ok(()));
    assert_eq!(shown(Store::Honto, "https://honto.jp"), Ok(()));
    for (store, origin) in [
        (Store::Kindle, "https://www.amazon.co.jp"),
        (Store::Kobo, "https://read.amazon.co.jp"),
    ] {
        let elsewhere = Err(CollectError::NOT_ON_STORE);
        assert_eq!(shown(store, origin), elsewhere, "{origin}");
    }
}

#[test]
fn a_window_whose_page_failed_to_load_is_not_a_closed_one() {
    let shown = |open| store_page_shown(Store::Kobo, None, open);
    assert_eq!(shown(true), Err(CollectError::NOT_ON_STORE));
    assert_eq!(shown(false), Err(CollectError::WINDOW_GONE));
}

fn told(errors: &[CollectError]) -> Vec<String> {
    errors.iter().map(ToString::to_string).collect()
}

#[test]
fn errors_about_the_store_window_explain_what_to_do() {
    let errors = [
        CollectError::UNKNOWN_STORE,
        CollectError::NOT_A_STORE_PAGE,
        CollectError::WINDOW_GONE,
        CollectError::NOT_ON_STORE,
        CollectError::Window("窓の失敗".to_owned()),
    ];
    assert_eq!(
        told(&errors),
        [
            "対応していないストアです",
            "ストアの公式ページ以外は開きません",
            "ログインの窓が閉じられました",
            "ログインの窓がストアのページを表示していません。ログインして本棚を開いてから読み込んでください",
            "窓を開けませんでした: 窓の失敗",
        ]
    );
}

#[test]
fn errors_while_reading_explain_what_to_do() {
    let errors = [
        CollectError::LoginNeeded(Store::Kobo),
        CollectError::PAGE_TOO_SLOW,
        CollectError::TOO_SLOW,
        CollectError::UNKNOWN_BOOK,
        CollectError::OnPage("ページの文言".to_owned()),
    ];
    assert_eq!(
        told(&errors),
        [
            "開いた窓で楽天Koboにログインしてから、もう一度「楽天Koboから読み込む」を押してください",
            "ストアのページが時間内に開きませんでした。もう一度押してください",
            "本棚の読み込みが時間内に終わりませんでした。もう一度押してください",
            "この本を開けませんでした。ストアから読み込み直してください",
            "ページの文言",
        ]
    );
}

#[test]
fn errors_reach_the_screen_as_plain_text() {
    assert_eq!(
        serde_json::to_string(&CollectError::TOO_SLOW).unwrap(),
        serde_json::to_string(&CollectError::TOO_SLOW.to_string()).unwrap()
    );
}

#[test]
fn a_reply_lost_while_the_page_changes_is_not_a_closed_window() {
    use hondana_adapters::desktop::{page_reply, read_page_state};
    let lost = page_reply(None, true).unwrap();
    assert_eq!(read_page_state(Store::Kobo, &lost), PageState::Loading);
    assert_eq!(page_reply(None, false), Err(CollectError::WINDOW_GONE));
    assert_eq!(page_reply(Some("42".to_owned()), true), Ok("42".to_owned()));
}

#[test]
fn an_expired_sign_in_found_on_the_page_asks_to_log_in() {
    let mut wait = CollectWait::new(Store::Honto);
    assert_eq!(
        wait.observe(Probe::LoginNeeded),
        Step::Stop(CollectError::LoginNeeded(Store::Honto))
    );
}

#[test]
fn a_page_that_says_it_needs_a_login_is_understood() {
    use hondana_adapters::desktop::read_probe;
    let raw = serde_json::to_string(r#"{"state":"login"}"#).unwrap();
    assert_eq!(read_probe(&raw), Probe::LoginNeeded);
}
