#![allow(clippy::unwrap_used)]

use hondana_adapters::desktop::{
    CollectError, MAX_READER_CHECKS, PageState, Probe, READER_POLL, ReaderWait,
    Step, WAITING_READERS, judge_reader_look, reader_program,
    reader_window_label, store_window_label, waiting_reader_store,
};
use hondana_domain::Store;

#[test]
fn every_reader_window_is_a_store_window_of_its_own_without_any_grant() {
    let labels: std::collections::BTreeSet<&str> = Store::ALL
        .into_iter()
        .flat_map(|store| {
            [reader_window_label(store), store_window_label(store)]
        })
        .collect();
    assert_eq!(labels.len(), Store::ALL.len() * 2);
    assert!(labels.iter().all(|label| label.starts_with("store-")));
}

#[test]
fn only_readers_that_need_the_library_wait_in_the_background() {
    assert_eq!(WAITING_READERS, [Store::Kobo, Store::Honto]);
    assert_eq!(waiting_reader_store("store-kobo-reader"), Some(Store::Kobo));
    assert_eq!(
        waiting_reader_store("store-honto-reader"),
        Some(Store::Honto)
    );
    for label in ["store-kindle-reader", "store-honto", "main", ""] {
        assert_eq!(waiting_reader_store(label), None, "{label}");
    }
}

#[test]
fn the_program_opens_exactly_the_chosen_book() {
    let kobo = reader_program(Store::Kobo, "abc123").unwrap();
    assert!(kobo.starts_with("(()=>{const HONDANA_BOOK_ID=\"abc123\";"));
    assert!(kobo.contains("webreaderAuthLink"));
    assert!(kobo.ends_with("})()"));
    let honto = reader_program(Store::Honto, "12345678").unwrap();
    assert!(honto.starts_with("(()=>{const HONDANA_BOOK_ID=\"12345678\";"));
    assert!(honto.contains("/view_interface.php"));
}

#[test]
fn a_book_id_that_could_carry_code_is_refused() {
    for store in Store::ALL {
        for id in ["", "a\");alert(1);(\"", "a b", "../x"] {
            assert_eq!(
                reader_program(store, id),
                Err(CollectError::UNKNOWN_BOOK),
                "{id}"
            );
        }
    }
    assert_eq!(
        reader_program(Store::Honto, "abc"),
        Err(CollectError::UNKNOWN_BOOK)
    );
    assert_eq!(
        reader_program(Store::Kindle, "B000000001"),
        Err(CollectError::UNKNOWN_BOOK)
    );
}

#[test]
fn an_expired_sign_in_is_reported_while_opening_a_book() {
    let mut wait = ReaderWait::new(Store::Honto);
    assert_eq!(
        wait.observe(PageState::Ready, Probe::LoginNeeded),
        Step::Stop(CollectError::LoginNeeded(Store::Honto))
    );
}

#[test]
fn leaving_the_library_means_the_reader_opened() {
    let mut wait = ReaderWait::new(Store::Kobo);
    assert_eq!(
        wait.observe(PageState::Ready, Probe::Waiting),
        Step::KeepWaiting
    );
    assert_eq!(
        wait.observe(PageState::Loading, Probe::Waiting),
        Step::KeepWaiting
    );
    assert_eq!(
        wait.observe(PageState::Elsewhere, Probe::Waiting),
        Step::Proceed(())
    );
}

#[test]
fn a_refusal_on_the_page_is_passed_on() {
    let mut wait = ReaderWait::new(Store::Kobo);
    assert_eq!(
        wait.observe(PageState::Ready, Probe::Failed("読めません".to_owned())),
        Step::Stop(CollectError::OnPage("読めません".to_owned()))
    );
}

#[test]
fn a_reader_that_never_opens_gives_up() {
    let mut wait = ReaderWait::new(Store::Kobo);
    for _ in 1..MAX_READER_CHECKS {
        assert_eq!(
            wait.observe(PageState::Ready, Probe::Waiting),
            Step::KeepWaiting
        );
    }
    assert_eq!(
        wait.observe(PageState::Ready, Probe::Waiting),
        Step::Stop(CollectError::PAGE_TOO_SLOW)
    );
}

#[test]
fn needing_to_log_in_says_the_book_opens_after_logging_in() {
    let error = CollectError::LoginNeeded(Store::Kobo).while_opening_a_book();
    assert_eq!(
        error.to_string(),
        "開いた窓で楽天Koboにログインしてください。ログインが済むと、この本が開きます"
    );
    assert_eq!(
        CollectError::WINDOW_GONE.while_opening_a_book(),
        CollectError::WINDOW_GONE
    );
}

#[test]
fn a_kindle_book_opens_in_the_app_only_at_the_kindle_reader() {
    use hondana_adapters::desktop::kindle_reader_link;
    assert_eq!(
        kindle_reader_link(
            "https://read.amazon.co.jp/kindle-library/manga-wr/B000000001"
        )
        .map(|u| u.as_str().to_owned()),
        Ok(String::from(
            "https://read.amazon.co.jp/kindle-library/manga-wr/B000000001"
        ))
    );
    assert_eq!(
        kindle_reader_link("https://www.amazon.co.jp/dp/B000000001"),
        Err(CollectError::NOT_A_STORE_PAGE)
    );
    assert_eq!(
        kindle_reader_link("https://books.rakuten.co.jp/e-book/kobo/library/"),
        Err(CollectError::NOT_A_STORE_PAGE)
    );
    assert_eq!(
        kindle_reader_link("http://read.amazon.co.jp/?asin=B000000001"),
        Err(CollectError::NOT_A_STORE_PAGE)
    );
}

#[test]
fn the_reader_is_watched_often_but_still_given_twenty_seconds() {
    assert!(READER_POLL <= std::time::Duration::from_millis(200));
    assert!(
        READER_POLL.saturating_mul(MAX_READER_CHECKS)
            >= std::time::Duration::from_secs(20)
    );
}

#[test]
fn warming_up_never_touches_a_window_that_may_be_showing_a_book() {
    use hondana_adapters::desktop::{
        ReaderErrand, ReaderWindowMove, reader_window_move,
    };
    for at_library in [true, false] {
        assert_eq!(
            reader_window_move(ReaderErrand::WarmUp, at_library),
            ReaderWindowMove::LeaveAsIs
        );
    }
    assert_eq!(
        reader_window_move(ReaderErrand::OpenABook, true),
        ReaderWindowMove::LeaveAsIs
    );
    assert_eq!(
        reader_window_move(ReaderErrand::OpenABook, false),
        ReaderWindowMove::ReturnToLibrary
    );
}

fn look(origin: &str, ready: &str, drawn: u32) -> String {
    look_at(origin, "/", ready, drawn)
}

fn look_at(origin: &str, path: &str, ready: &str, drawn: u32) -> String {
    let page = serde_json::json!({"origin": origin, "path": path,
        "ready": ready, "drawn": drawn, "text": 900});
    serde_json::to_string(&page.to_string()).unwrap()
}

const READERS: [(Store, &str); 3] = [
    (Store::Kindle, "https://read.amazon.co.jp"),
    (Store::Kobo, "https://readnow.kobo.com"),
    (Store::Honto, "https://bs.web-viewer.honto.jp"),
];

#[test]
fn the_live_check_passes_only_when_a_page_is_drawn() {
    for (store, origin) in READERS {
        let passes = |raw: &str| judge_reader_look(store, raw).is_ok();
        assert!(passes(&look(origin, "complete", 1)));
        assert!(!passes(&look(origin, "complete", 0)), "白い画面");
        assert!(!passes(&look(origin, "loading", 1)), "読み込み中");
        assert!(!passes("null"), "返事なし");
    }
}

#[test]
fn the_live_check_passes_only_in_the_official_reader() {
    let elsewhere = [
        "https://www.amazon.co.jp",
        "https://honto.jp",
        "https://books.rakuten.co.jp",
        "http://bs.web-viewer.honto.jp",
        "null",
    ];
    for (store, _) in READERS {
        for origin in elsewhere {
            let seen = look(origin, "complete", 1);
            assert!(judge_reader_look(store, &seen).is_err(), "{origin}");
        }
    }
}

#[test]
fn falling_back_to_the_kindle_shelf_is_not_a_reader() {
    let shelf = look_at(
        "https://read.amazon.co.jp",
        "/kindle-library",
        "complete",
        30,
    );
    assert!(judge_reader_look(Store::Kindle, &shelf).is_err());
}

mod kindle_opening {
    use hondana_adapters::desktop::{CollectError, KindleOpening, Step};
    use hondana_domain::Store;

    const BOOK: &str = "https://read.amazon.co.jp/?asin=B000000001";
    const OTHER: &str = "https://read.amazon.co.jp/?asin=B000000002";
    const SIGN_IN: &str = "https://www.amazon.co.jp/ap/signin?openid=x";

    fn watch_of(pages: &[&str]) -> Vec<Step<()>> {
        let mut watch = KindleOpening::new();
        pages.iter().map(|page| watch.observe(page)).collect()
    }

    fn last_of(pages: &[&str]) -> Step<()> {
        watch_of(pages).pop().unwrap()
    }

    #[test]
    fn the_book_staying_in_the_reader_counts_as_opened() {
        let steady = vec![BOOK; KindleOpening::LOOKS_AT_BOOK];
        assert_eq!(last_of(&steady), Step::Proceed(()));
        assert_eq!(last_of(&steady[1..]), Step::KeepWaiting);
    }

    #[test]
    fn the_sign_in_page_means_the_login_ran_out() {
        let needed = Step::Stop(CollectError::LoginNeededToRead(Store::Kindle));
        assert_eq!(last_of(&[BOOK, SIGN_IN, SIGN_IN]), needed);
        let landing = "https://read.amazon.co.jp/landing?x=1";
        assert_eq!(last_of(&[landing, landing]), needed);
        assert_eq!(last_of(&[SIGN_IN]), Step::KeepWaiting);
    }

    #[test]
    fn a_reader_that_moves_elsewhere_still_counts_as_opened() {
        let moved = vec![OTHER; KindleOpening::LOOKS_AT_BOOK];
        assert_eq!(last_of(&moved), Step::Proceed(()));
        let library = "https://read.amazon.co.jp/kindle-library";
        let wandering: Vec<&str> = [BOOK, OTHER, library]
            .into_iter()
            .cycle()
            .take(KindleOpening::LOOKS_AT_BOOK)
            .collect();
        assert_eq!(last_of(&wandering), Step::Proceed(()));
    }

    #[test]
    fn a_login_page_that_passes_by_does_not_stop_the_book() {
        let mut pages = vec![SIGN_IN];
        pages.extend([BOOK; KindleOpening::LOOKS_AT_BOOK]);
        assert_eq!(last_of(&pages), Step::Proceed(()));
    }

    #[test]
    fn a_reader_that_never_settles_gives_up() {
        let loading = vec!["about:blank"; KindleOpening::MOST_LOOKS];
        assert_eq!(last_of(&loading), Step::Stop(CollectError::PAGE_TOO_SLOW));
        assert_eq!(last_of(&loading[1..]), Step::KeepWaiting);
    }
}

#[test]
fn stores_that_open_books_through_their_shelf_keep_a_reader_waiting() {
    use hondana_adapters::{BookOpening, profile};
    for store in Store::ALL {
        let through = profile(store).opening == BookOpening::ThroughShelf;
        assert_eq!(WAITING_READERS.contains(&store), through, "{store:?}");
    }
}
