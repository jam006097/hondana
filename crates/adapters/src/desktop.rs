use hondana_domain::Store;
use serde::Deserialize;

pub const PROBE_SCRIPT: &str = "typeof window.__hondanaDesktopProbe==='function'?window.__hondanaDesktopProbe():null";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Probe {
    Waiting,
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
    }
}

pub fn store_window_label(store: Store) -> &'static str {
    match store {
        Store::Kindle => "store-kindle",
        Store::Kobo => "store-kobo",
    }
}

pub fn library_page_url(store: Store) -> &'static str {
    match store {
        Store::Kindle => "https://read.amazon.co.jp/kindle-library",
        Store::Kobo => "https://books.rakuten.co.jp/e-book/kobo/library/",
    }
}

fn spec_name(store: Store) -> &'static str {
    match store {
        Store::Kindle => "HONDANA_KINDLE_SPEC",
        Store::Kobo => "HONDANA_KOBO_SPEC",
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
        ("failed", _, Some(message)) => Probe::Failed(message),
        _ => Probe::Waiting,
    }
}

const COMMON_SOURCE: &str = include_str!("../../../bookmarklet/common.js");
const KINDLE_SOURCE: &str = include_str!("../../../bookmarklet/kindle.js");
const KOBO_SOURCE: &str = include_str!("../../../bookmarklet/kobo.js");
const DESKTOP_SOURCE: &str = include_str!("../../../bookmarklet/desktop.js");

pub fn store_collector(store: Store) -> String {
    let store_source = match store {
        Store::Kindle => KINDLE_SOURCE,
        Store::Kobo => KOBO_SOURCE,
    };
    collector_program(store, &[COMMON_SOURCE, store_source, DESKTOP_SOURCE].concat())
}
