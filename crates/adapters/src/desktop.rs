use hondana_domain::{HttpsUrl, Store, official_store_link};
use serde::Deserialize;

use crate::import::is_listed_id;
use crate::store_for_origin;

mod reader;
mod update;
mod wait;

pub use update::{
    UPDATE_BASE_URL, UPDATE_ENDPOINT, UpdateError, UpdateRelease, update_manifest, update_platform, updater_pubkey,
};

pub use reader::{ReaderErrand, ReaderWindowMove, judge_reader_look, reader_window_move};

pub use wait::{
    CollectError, CollectWait, LibraryWait, MAX_PAGE_CHECKS, MAX_PROBES, MAX_READER_CHECKS, READER_POLL, ReaderWait,
    Step, page_reply, parse_store_code, store_origin_matches,
};

pub const PROBE_SCRIPT: &str = "typeof window.__hondanaDesktopProbe==='function'?window.__hondanaDesktopProbe():null";

pub const READER_LOOK_SCRIPT: &str = include_str!("../../../bookmarklet/reader-look.js");
pub const PAGE_STATE_SCRIPT: &str = "JSON.stringify({origin:location.origin,ready:document.readyState})";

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
        .ok_or(CollectError::NotAStorePage)
}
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
    if store_for_origin(&page.origin) != Some(store) {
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

fn spec_name(store: Store) -> &'static str {
    match store {
        Store::Kindle => "HONDANA_KINDLE_SPEC",
        Store::Kobo => "HONDANA_KOBO_SPEC",
        Store::Honto => "HONDANA_HONTO_SPEC",
    }
}

pub fn collector_program(store: Store, sources: &str) -> String {
    let spec = spec_name(store);
    format!(
        "(()=>{{{sources}\nwindow.__hondanaDesktopProbe=()=>hondanaDesktopProbe(window);hondanaCollectForDesktop(window,hondanaBrowserEnv(),{spec});}})()"
    )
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

const COMMON_SOURCE: &str = include_str!("../../../bookmarklet/common.js");
const KINDLE_SOURCE: &str = include_str!("../../../bookmarklet/kindle.js");
const KOBO_SOURCE: &str = include_str!("../../../bookmarklet/kobo.js");
const HONTO_SOURCE: &str = include_str!("../../../bookmarklet/honto.js");
const DESKTOP_SOURCE: &str = include_str!("../../../bookmarklet/desktop.js");

pub fn store_collector(store: Store) -> String {
    let store_source = match store {
        Store::Kindle => KINDLE_SOURCE,
        Store::Kobo => KOBO_SOURCE,
        Store::Honto => HONTO_SOURCE,
    };
    collector_program(store, &[COMMON_SOURCE, store_source, DESKTOP_SOURCE].concat())
}

const KOBO_READER_SOURCE: &str = include_str!("../../../bookmarklet/kobo-reader.js");
const HONTO_READER_SOURCE: &str = include_str!("../../../bookmarklet/honto-reader.js");

pub fn reader_program(store: Store, book_id: &str) -> Result<String, CollectError> {
    if !is_listed_id(store, book_id) {
        return Err(CollectError::UnknownBook);
    }
    let (source, open) = match store {
        Store::Kindle => return Err(CollectError::UnknownBook),
        Store::Kobo => (KOBO_READER_SOURCE, "hondanaOpenKoboBook(window,hondanaKoboReaderEnv()"),
        Store::Honto => (
            HONTO_READER_SOURCE,
            "hondanaOpenHontoBook(window,hondanaHontoReaderEnv()",
        ),
    };
    let sources = [COMMON_SOURCE, DESKTOP_SOURCE, source].concat();
    Ok(format!(
        "(()=>{{{sources}\nwindow.__hondanaDesktopProbe=()=>hondanaDesktopProbe(window);{open},\"{book_id}\");}})()"
    ))
}
