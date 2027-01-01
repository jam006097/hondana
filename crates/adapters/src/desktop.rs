use hondana_domain::{HttpsUrl, Store, official_store_link};
use serde::Deserialize;

use crate::store_for_origin;

mod login;
mod program;
mod reader;
mod update;
mod wait;

pub use login::{
    LOGIN_EVENT, LoginNews, LoginReport, PageWatch, never_opened,
    store_of_window,
};

pub use program::{
    PAGE_STATE_SCRIPT, PROBE_SCRIPT, READER_LOOK_SCRIPT, reader_program,
    store_collector,
};

pub use update::{
    MENU_CHECK_EVENT, UPDATE_BASE_URL, UPDATE_ENDPOINT, UpdateError,
    UpdateRelease, update_manifest, update_platform, updater_pubkey,
};

pub use reader::{
    ReaderErrand, ReaderWindowMove, judge_reader_look, reader_window_move,
};

pub use wait::{
    CollectError, CollectWait, LibraryWait, MAX_PAGE_CHECKS, MAX_PROBES,
    MAX_READER_CHECKS, READER_POLL, ReaderWait, Step, UNREADABLE_REPLY,
    is_unreadable_reply, page_reply, parse_store_code, store_origin_matches,
};

pub fn reader_window_label(store: Store) -> &'static str {
    match store {
        Store::Kindle => "store-kindle-reader",
        Store::Kobo => "store-kobo-reader",
        Store::Honto => "store-honto-reader",
    }
}

pub const WAITING_READERS: [Store; 2] = [Store::Kobo, Store::Honto];

pub fn waiting_reader_store(label: &str) -> Option<Store> {
    WAITING_READERS
        .into_iter()
        .find(|store| reader_window_label(*store) == label)
}

pub fn kindle_reader_link(raw: &str) -> Result<HttpsUrl, CollectError> {
    official_store_link(raw)
        .filter(|url| Store::Kindle.is_official_link(url))
        .ok_or(CollectError::NOT_A_STORE_PAGE)
}

const PAGE_NOT_OPENED: &str = "null";
const PAGE_LOADED: &str = "complete";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageState {
    Ready,
    Loading,
    Elsewhere,
}

#[derive(Deserialize)]
struct PageStateDto {
    origin: String,
    ready: String,
}

pub fn read_page_state(store: Store, raw: &str) -> PageState {
    let Ok(Some(text)) = serde_json::from_str::<Option<String>>(raw) else {
        return PageState::Loading;
    };
    let Ok(page) = serde_json::from_str::<PageStateDto>(&text) else {
        return PageState::Loading;
    };
    if page.origin == PAGE_NOT_OPENED {
        PageState::Loading
    } else if store_for_origin(&page.origin) != Some(store) {
        PageState::Elsewhere
    } else if page.ready == PAGE_LOADED {
        PageState::Ready
    } else {
        PageState::Loading
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Probe {
    Waiting,
    LoginNeeded,
    Done(String),
    Failed(String),
}

#[derive(Deserialize)]
struct ProbeDto {
    state: String,
    payload: Option<String>,
    message: Option<String>,
}

pub fn store_code(store: Store) -> &'static str {
    match store {
        Store::Kindle => "kindle",
        Store::Kobo => "kobo",
        Store::Honto => "honto",
    }
}

pub fn store_window_label(store: Store) -> &'static str {
    match store {
        Store::Kindle => "store-kindle",
        Store::Kobo => "store-kobo",
        Store::Honto => "store-honto",
    }
}

pub fn library_page_url(store: Store) -> &'static str {
    match store {
        Store::Kindle => "https://read.amazon.co.jp/kindle-library",
        Store::Kobo => "https://books.rakuten.co.jp/e-book/kobo/library/",
        Store::Honto => "https://honto.jp/my/shelf.html",
    }
}

pub fn read_probe(raw: &str) -> Probe {
    let Ok(Some(text)) = serde_json::from_str::<Option<String>>(raw) else {
        return Probe::Waiting;
    };
    let Ok(dto) = serde_json::from_str::<ProbeDto>(&text) else {
        return Probe::Waiting;
    };
    match (dto.state.as_str(), dto.payload, dto.message) {
        ("done", Some(payload), _) => Probe::Done(payload),
        ("login", _, _) => Probe::LoginNeeded,
        ("failed", _, Some(message)) => Probe::Failed(message),
        _ => Probe::Waiting,
    }
}
