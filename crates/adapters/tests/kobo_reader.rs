#![allow(clippy::unwrap_used)]

use hondana_adapters::desktop::{
    CollectError, KOBO_READER_WINDOW, MAX_READER_CHECKS, PageState, Probe, READER_POLL, ReaderWait, Step,
    kobo_reader_program,
};
use hondana_domain::Store;

#[test]
fn the_reader_window_is_a_store_window_without_any_grant() {
    assert!(KOBO_READER_WINDOW.starts_with("store-"));
}

#[test]
fn the_program_opens_exactly_the_chosen_book() {
    let program = kobo_reader_program("abc123").unwrap();
    assert!(program.contains("async function hondanaOpenKoboBook("));
    assert!(program.contains("window.__hondanaDesktopProbe=()=>hondanaDesktopProbe(window);"));
    assert!(program.ends_with("hondanaOpenKoboBook(window,hondanaKoboReaderEnv(),\"abc123\");})()"));
}

#[test]
fn a_book_id_that_could_carry_code_is_refused() {
    for id in ["", "a\");alert(1);(\"", "a b", "../x"] {
        assert_eq!(kobo_reader_program(id), Err(CollectError::UnknownBook), "{id}");
    }
}

#[test]
fn leaving_the_library_means_the_reader_opened() {
    let mut wait = ReaderWait::default();
    assert_eq!(wait.observe(PageState::Ready, Probe::Waiting), Step::KeepWaiting);
    assert_eq!(wait.observe(PageState::Loading, Probe::Waiting), Step::KeepWaiting);
    assert_eq!(wait.observe(PageState::Elsewhere, Probe::Waiting), Step::Proceed(()));
}

#[test]
fn a_refusal_on_the_page_is_passed_on() {
    let mut wait = ReaderWait::default();
    assert_eq!(
        wait.observe(PageState::Ready, Probe::Failed("読めません".to_owned())),
        Step::Stop(CollectError::OnPage("読めません".to_owned()))
    );
}

#[test]
fn a_reader_that_never_opens_gives_up() {
    let mut wait = ReaderWait::default();
    for _ in 1..MAX_READER_CHECKS {
        assert_eq!(wait.observe(PageState::Ready, Probe::Waiting), Step::KeepWaiting);
    }
    assert_eq!(
        wait.observe(PageState::Ready, Probe::Waiting),
        Step::Stop(CollectError::PageTooSlow)
    );
}

#[test]
fn needing_to_log_in_says_to_press_the_book_again() {
    let error = CollectError::LoginNeeded(Store::Kobo).while_opening_a_book();
    assert_eq!(
        error.to_string(),
        "開いた窓で楽天Koboにログインしてから、もう一度本を押してください"
    );
    assert_eq!(
        CollectError::WindowGone.while_opening_a_book(),
        CollectError::WindowGone
    );
}

#[test]
fn a_kindle_book_opens_in_the_app_only_at_the_kindle_reader() {
    use hondana_adapters::desktop::{CollectError, KINDLE_READER_WINDOW, KOBO_READER_WINDOW, kindle_reader_link};
    assert_eq!(
        kindle_reader_link("https://read.amazon.co.jp/kindle-library/manga-wr/B000000001")
            .map(|u| u.as_str().to_owned()),
        Ok(String::from(
            "https://read.amazon.co.jp/kindle-library/manga-wr/B000000001"
        ))
    );
    assert_eq!(
        kindle_reader_link("https://www.amazon.co.jp/dp/B000000001"),
        Err(CollectError::NotAStorePage)
    );
    assert_eq!(
        kindle_reader_link("https://books.rakuten.co.jp/e-book/kobo/library/"),
        Err(CollectError::NotAStorePage)
    );
    assert_eq!(
        kindle_reader_link("http://read.amazon.co.jp/?asin=B000000001"),
        Err(CollectError::NotAStorePage)
    );
    assert!(KINDLE_READER_WINDOW.starts_with("store-"));
    assert_ne!(KINDLE_READER_WINDOW, KOBO_READER_WINDOW);
}

#[test]
fn the_reader_is_watched_often_but_still_given_twenty_seconds() {
    assert!(READER_POLL <= std::time::Duration::from_millis(200));
    assert!(READER_POLL.saturating_mul(MAX_READER_CHECKS) >= std::time::Duration::from_secs(20));
}
