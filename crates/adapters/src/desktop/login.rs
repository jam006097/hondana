use hondana_domain::Store;

use super::{
    CollectError, Step, library_page_url, reader_window_label,
    store_window_label,
};
use crate::login_news::{LoginNews, LoginReport};

impl LoginReport {
    pub fn from_page(store: Store, url: &str) -> Option<Self> {
        let news = if shows_library(store, url) {
            LoginNews::LibraryShown
        } else if login_pages(store).iter().any(|page| url.starts_with(page)) {
            LoginNews::LoginPageShown
        } else {
            return None;
        };
        Some(Self { store, news })
    }

    pub fn refused_on(store: Store, url: &str) -> Self {
        let news = if shows_library(store, url) {
            LoginNews::Refused
        } else {
            LoginNews::LoginPageShown
        };
        Self { store, news }
    }
}

const KINDLE_READERS: [&str; 2] = [
    "https://read.amazon.co.jp/?asin=",
    "https://read.amazon.co.jp/manga/",
];

fn shows_library(store: Store, url: &str) -> bool {
    let reading = store == Store::Kindle
        && KINDLE_READERS.iter().any(|page| url.starts_with(page));
    reading || url.starts_with(library_page_url(store))
}

const BLANK_PAGE: &str = "about:blank";

pub fn never_opened(url: Option<&str>) -> bool {
    url.is_none_or(|url| url == BLANK_PAGE)
}

fn login_pages(store: Store) -> &'static [&'static str] {
    match store {
        Store::Kindle => &[
            "https://read.amazon.co.jp/landing",
            "https://www.amazon.co.jp/ap/",
        ],
        Store::Kobo => &["https://login.account.rakuten.com/"],
        Store::Honto => &["https://honto.jp/reg/login"],
    }
}

pub fn store_of_window(label: &str) -> Option<Store> {
    Store::ALL.into_iter().find(|store| {
        [store_window_label(*store), reader_window_label(*store)]
            .contains(&label)
    })
}

const LOOKS_AT_LIBRARY: u32 = 3;
const LOOKS_AT_LOGIN_PAGE: u32 = 2;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageWatch {
    store: Store,
    seen: Option<LoginReport>,
    looks: u32,
    told: Option<LoginReport>,
}

impl PageWatch {
    pub fn new(store: Store) -> Self {
        Self {
            store,
            seen: None,
            looks: 0,
            told: None,
        }
    }

    pub fn observe(&mut self, url: &str) -> Option<LoginReport> {
        let now = LoginReport::from_page(self.store, url);
        let before = if now == self.seen { self.looks } else { 0 };
        self.seen = now;
        self.looks = before.saturating_add(1);
        let news = self.last_word()?;
        if self.looks < looks_needed(news.news) {
            return None;
        }
        self.told = Some(news);
        Some(news)
    }

    pub fn last_word(&self) -> Option<LoginReport> {
        self.seen.filter(|_| self.seen != self.told)
    }
}

fn looks_needed(news: LoginNews) -> u32 {
    if news == LoginNews::LibraryShown {
        LOOKS_AT_LIBRARY
    } else {
        LOOKS_AT_LOGIN_PAGE
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KindleOpening {
    book: String,
    at_book: usize,
    at_login: usize,
    looks: usize,
}

fn kindle_book_of(link: &str) -> String {
    let by_query = link.split_once("asin=").map(|(_, rest)| rest);
    let by_path = link.rsplit('/').next();
    by_query
        .or(by_path)
        .unwrap_or_default()
        .split(['&', '?', '#'])
        .next()
        .unwrap_or_default()
        .to_owned()
}

impl KindleOpening {
    pub const LOOKS_AT_BOOK: usize = 10;
    pub const LOOKS_AT_LOGIN: usize = 2;
    pub const MOST_LOOKS: usize = 100;

    pub fn new(link: &str) -> Self {
        Self {
            book: kindle_book_of(link),
            at_book: 0,
            at_login: 0,
            looks: 0,
        }
    }

    pub fn observe(&mut self, url: &str) -> Step<()> {
        self.count(url);
        if self.at_book >= Self::LOOKS_AT_BOOK {
            Step::Proceed(())
        } else if self.at_login >= Self::LOOKS_AT_LOGIN {
            Step::Stop(CollectError::LoginNeededToRead(Store::Kindle))
        } else if self.looks >= Self::MOST_LOOKS {
            Step::Stop(CollectError::PAGE_TOO_SLOW)
        } else {
            Step::KeepWaiting
        }
    }

    fn count(&mut self, url: &str) {
        let seen = LoginReport::from_page(Store::Kindle, url).map(|r| r.news);
        let this_book = !self.book.is_empty() && url.contains(&self.book);
        let reading = seen == Some(LoginNews::LibraryShown) && this_book;
        let login = seen == Some(LoginNews::LoginPageShown);
        self.at_book = if reading {
            self.at_book.saturating_add(1)
        } else {
            0
        };
        self.at_login = if login {
            self.at_login.saturating_add(1)
        } else {
            0
        };
        self.looks = self.looks.saturating_add(1);
    }
}
