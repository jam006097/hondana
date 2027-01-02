use hondana_adapters::desktop::{LoginNews, LoginReport};
use hondana_adapters::presenter::{
    BookAfterLogin, OpeningReply, StoreWindow, opening_reply,
};
use hondana_domain::Store;

fn heard(store: Store, news: LoginNews) -> LoginReport {
    LoginReport { store, news }
}

#[test]
fn a_refusal_to_read_asks_to_log_in_and_other_failures_say_why() {
    for store in Store::ALL {
        let words = StoreWindow::login_to_read_notice(store);
        let asked = opening_reply(store, Err(words.clone()));
        assert_eq!(asked, OpeningReply::LogInFirst(words));
        assert_eq!(opening_reply(store, Ok(())), OpeningReply::Opened);
    }
    for store in [Store::Kobo, Store::Honto] {
        let failed = opening_reply(store, Err(String::from("だめ")));
        assert_eq!(failed, OpeningReply::Refused(String::from("だめ")));
    }
    let kobo_words = Err(StoreWindow::login_to_read_notice(Store::Kobo));
    let mixed = opening_reply(Store::Kindle, kobo_words);
    assert_eq!(mixed, OpeningReply::OpenElsewhere);
}

#[test]
fn a_kindle_book_that_did_not_open_in_the_app_opens_in_the_browser() {
    let failed = opening_reply(Store::Kindle, Err(String::from("だめ")));
    assert_eq!(failed, OpeningReply::OpenElsewhere);
}

#[test]
fn the_login_notice_says_the_book_opens_after_logging_in() {
    let words = StoreWindow::login_to_read_notice(Store::Kindle);
    assert!(words.contains("Kindleにログイン"), "{words}");
    assert!(words.contains("この本が開きます"), "{words}");
}

#[test]
fn the_waiting_book_opens_once_its_store_shows_the_shelf() {
    let mut after = BookAfterLogin::default();
    after.wait(Store::Kobo, "k1");
    assert_eq!(
        after.hear(heard(Store::Kindle, LoginNews::LibraryShown)),
        None
    );
    assert_eq!(
        after.hear(heard(Store::Kobo, LoginNews::LoginPageShown)),
        None
    );
    assert_eq!(
        after.hear(heard(Store::Kobo, LoginNews::LibraryShown)),
        Some("k1")
    );
    assert_eq!(
        after.hear(heard(Store::Kobo, LoginNews::LibraryShown)),
        None
    );
}

#[test]
fn a_list_read_after_logging_in_opens_the_waiting_book_too() {
    let mut after = BookAfterLogin::default();
    after.wait(Store::Honto, "h1");
    let read = heard(Store::Honto, LoginNews::ListRead);
    assert_eq!(after.hear(read), Some("h1"));
}

#[test]
fn pressing_another_book_forgets_the_waiting_one() {
    let mut after = BookAfterLogin::default();
    after.wait(Store::Kindle, "a");
    after.forget();
    let shown = heard(Store::Kindle, LoginNews::LibraryShown);
    assert_eq!(after.hear(shown), None);
}

#[test]
fn a_wait_runs_out_only_for_its_own_book() {
    let mut after = BookAfterLogin::default();
    let first = after.wait(Store::Kindle, "a");
    let second = after.wait(Store::Kindle, "b");
    after.run_out(first);
    let shown = heard(Store::Kindle, LoginNews::LibraryShown);
    assert_eq!(after.clone().hear(shown), Some("b"));
    after.run_out(second);
    assert_eq!(after.hear(shown), None);
}

#[test]
fn a_reader_closed_before_it_settled_is_neither_opened_nor_sent_away() {
    let closed = String::from(StoreWindow::WINDOW_CLOSED);
    for store in Store::ALL {
        let reply = opening_reply(store, Err(closed.clone()));
        assert_eq!(reply, OpeningReply::Refused(closed.clone()));
    }
}
