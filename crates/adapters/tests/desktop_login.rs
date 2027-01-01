use hondana_adapters::desktop::{
    LoginNews, LoginReport, PageWatch, never_opened, store_of_window,
};
use hondana_adapters::presenter::{LoginBoard, LoginState};
use hondana_domain::Store;

fn page(store: Store, url: &str) -> Option<LoginNews> {
    LoginReport::from_page(store, url).map(|report| report.news)
}

fn after(news: &[LoginNews]) -> LoginState {
    news.iter()
        .fold(LoginState::default(), |state, news| state.after(*news))
}

#[test]
fn reaching_the_library_means_signed_in() {
    for (store, url) in [
        (Store::Kindle, "https://read.amazon.co.jp/kindle-library"),
        (
            Store::Kindle,
            "https://read.amazon.co.jp/kindle-library?x=1",
        ),
        (
            Store::Kobo,
            "https://books.rakuten.co.jp/e-book/kobo/library/",
        ),
        (Store::Honto, "https://honto.jp/my/shelf.html"),
    ] {
        assert_eq!(page(store, url), Some(LoginNews::LibraryShown), "{url}");
    }
}

#[test]
fn being_sent_to_a_sign_in_page_means_signed_out() {
    for (store, url) in [
        (Store::Kindle, "https://read.amazon.co.jp/landing"),
        (Store::Kindle, "https://www.amazon.co.jp/ap/signin?x=1"),
        (
            Store::Kobo,
            "https://login.account.rakuten.com/sso/authorize?x=1",
        ),
        (Store::Honto, "https://honto.jp/reg/login.html?insetAuth=on"),
    ] {
        assert_eq!(page(store, url), Some(LoginNews::LoginPageShown), "{url}");
    }
}

#[test]
fn other_pages_say_nothing_about_the_login() {
    for (store, url) in [
        (Store::Kindle, "https://www.amazon.co.jp/"),
        (Store::Kindle, "https://honto.jp/my/shelf.html"),
        (Store::Kobo, "https://books.rakuten.co.jp/"),
        (Store::Kobo, "about:blank"),
        (Store::Honto, "https://honto.jp/"),
        (Store::Honto, "https://honto.jp.evil.example/reg/login"),
    ] {
        assert_eq!(page(store, url), None, "{url}");
    }
}

#[test]
fn a_report_reaches_the_screen_unchanged() {
    for store in Store::ALL {
        for news in LoginNews::ALL {
            let report = LoginReport { store, news };
            assert_eq!(LoginReport::parse(&report.to_payload()), Some(report));
        }
    }
    for broken in ["", "kindle", "kindle other", "other library", "kindle "] {
        assert_eq!(LoginReport::parse(broken), None, "{broken}");
    }
}

#[test]
fn both_windows_of_a_store_belong_to_it() {
    assert_eq!(store_of_window("store-kindle"), Some(Store::Kindle));
    assert_eq!(store_of_window("store-kobo-reader"), Some(Store::Kobo));
    assert_eq!(store_of_window("main"), None);
}

#[test]
fn the_state_follows_what_the_store_showed() {
    assert_eq!(LoginState::default().label(), "確認中…");
    assert_eq!(after(&[LoginNews::LibraryShown]).label(), "ログイン済み");
    assert_eq!(after(&[LoginNews::ListRead]).label(), "ログイン済み");
    assert_eq!(after(&[LoginNews::LoginPageShown]).label(), "未ログイン");
    assert_eq!(after(&[LoginNews::Refused]).label(), "未ログイン");
    let logged_in = [LoginNews::LoginPageShown, LoginNews::LibraryShown];
    assert_eq!(after(&logged_in), LoginState::SignedIn);
}

#[test]
fn a_refused_login_is_not_undone_by_the_library_page_alone() {
    let reopened = [LoginNews::Refused, LoginNews::LibraryShown];
    assert_eq!(after(&reopened).label(), "未ログイン");
    let logged_in = [
        LoginNews::Refused,
        LoginNews::LoginPageShown,
        LoginNews::LibraryShown,
    ];
    assert_eq!(after(&logged_in), LoginState::SignedIn);
    let read = [LoginNews::Refused, LoginNews::ListRead];
    assert_eq!(after(&read), LoginState::SignedIn);
}

#[test]
fn a_store_that_never_answers_is_unknown() {
    let mut board = LoginBoard::default();
    board.hear(LoginReport {
        store: Store::Kindle,
        news: LoginNews::LibraryShown,
    });
    board.stop_waiting();
    assert_eq!(board.state(Store::Kindle), LoginState::SignedIn);
    assert_eq!(board.state(Store::Honto).label(), "確認できません");
    board.hear(LoginReport {
        store: Store::Honto,
        news: LoginNews::LoginPageShown,
    });
    assert_eq!(board.state(Store::Honto), LoginState::SignedOut);
    assert_eq!(board.state(Store::Kobo), LoginState::Unknown);
}

#[test]
fn each_state_has_its_own_look() {
    let keys = LoginState::ALL.map(LoginState::key);
    assert_eq!(keys, ["checking", "unknown", "in", "out", "out"]);
}

const LIBRARY: &str = "https://read.amazon.co.jp/kindle-library";
const LANDING: &str = "https://read.amazon.co.jp/landing";

fn told(news: LoginNews) -> LoginReport {
    let store = Store::Kindle;
    LoginReport { store, news }
}

#[test]
fn a_sign_in_page_counts_once_it_has_stayed() {
    let mut watch = PageWatch::new(Store::Kindle);
    assert_eq!(watch.observe(LIBRARY), None);
    assert_eq!(watch.observe(LANDING), None);
    assert_eq!(
        watch.observe(LANDING),
        Some(told(LoginNews::LoginPageShown))
    );
    assert_eq!(watch.observe(LANDING), None);
}

#[test]
fn the_library_must_stay_longer_since_a_redirect_starts_there() {
    let mut watch = PageWatch::new(Store::Kindle);
    assert_eq!(watch.observe(LIBRARY), None);
    assert_eq!(watch.observe(LIBRARY), None);
    assert_eq!(watch.observe(LIBRARY), Some(told(LoginNews::LibraryShown)));
    assert_eq!(watch.observe("https://www.amazon.co.jp/"), None);
    for _ in 0..4 {
        assert_eq!(watch.observe(LIBRARY), None);
    }
}

#[test]
fn closing_the_window_right_after_logging_in_still_counts() {
    let mut watch = PageWatch::new(Store::Kindle);
    watch.observe(LANDING);
    watch.observe(LANDING);
    assert_eq!(watch.last_word(), None);
    watch.observe(LIBRARY);
    assert_eq!(watch.last_word(), Some(told(LoginNews::LibraryShown)));
    assert_eq!(PageWatch::new(Store::Kindle).last_word(), None);
}

#[test]
fn a_window_without_a_page_never_opened() {
    assert!(never_opened(None));
    assert!(never_opened(Some("about:blank")));
    assert!(!never_opened(Some(LIBRARY)));
    assert!(!never_opened(Some(LANDING)));
}

#[test]
fn a_refusal_on_a_sign_in_page_is_just_signed_out() {
    let news = |url| LoginReport::refused_on(Store::Kindle, url).news;
    assert_eq!(news(LANDING), LoginNews::LoginPageShown);
    assert_eq!(news(LIBRARY), LoginNews::Refused);
    let elsewhere = news("https://www.amazon.co.jp/");
    assert_eq!(elsewhere, LoginNews::LoginPageShown);
}

#[test]
fn reading_in_the_kindle_window_means_signed_in() {
    for url in [
        "https://read.amazon.co.jp/?asin=B000000001",
        "https://read.amazon.co.jp/manga/B000000001",
    ] {
        let shown = Some(LoginNews::LibraryShown);
        assert_eq!(page(Store::Kindle, url), shown, "{url}");
        assert_eq!(page(Store::Kobo, url), None, "{url}");
    }
}

#[test]
fn a_slow_redirect_is_followed_until_the_login_page() {
    let mut watch = PageWatch::new(Store::Kindle);
    let pages = [LIBRARY, LIBRARY, LIBRARY, LIBRARY, LANDING, LANDING];
    let heard: Vec<_> = pages
        .into_iter()
        .filter_map(|page| watch.observe(page))
        .map(|report| (report.news, report.news.is_final()))
        .collect();
    assert_eq!(
        heard,
        [
            (LoginNews::LibraryShown, false),
            (LoginNews::LoginPageShown, true),
        ],
    );
}
