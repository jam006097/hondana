use hondana_domain::Store;

use super::{library_page_url, reader_window_label, store_window_label};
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
