use hondana_domain::Store;

use super::CollectError;
use crate::import::is_listed_id;

pub const PROBE_SCRIPT: &str = "typeof window.__hondanaDesktopProbe\
    ==='function'?window.__hondanaDesktopProbe():null";

pub const PAGE_STATE_SCRIPT: &str = "JSON.stringify(\
    {origin:location.origin,ready:document.readyState})";

pub const READER_LOOK_SCRIPT: &str = concat!(
    "(()=>{",
    include_str!("../../../../store-scripts/built/look.js"),
    "return hondanaLook.readerLook(document,location);})()"
);

pub fn store_collector(store: Store) -> &'static str {
    match store {
        Store::Kindle => {
            include_str!("../../../../store-scripts/built/collect-kindle.js")
        }
        Store::Kobo => {
            include_str!("../../../../store-scripts/built/collect-kobo.js")
        }
        Store::Honto => {
            include_str!("../../../../store-scripts/built/collect-honto.js")
        }
    }
}

fn reader_source(store: Store) -> Option<&'static str> {
    match store {
        Store::Kindle => None,
        Store::Kobo => {
            Some(include_str!("../../../../store-scripts/built/read-kobo.js"))
        }
        Store::Honto => Some(include_str!(
            "../../../../store-scripts/built/read-honto.js"
        )),
    }
}

pub fn reader_program(
    store: Store,
    book_id: &str,
) -> Result<String, CollectError> {
    reader_source(store)
        .filter(|_| is_listed_id(store, book_id))
        .map(|source| {
            format!(
                "(()=>{{const HONDANA_BOOK_ID=\"{book_id}\";\n{source}}})()"
            )
        })
        .ok_or(CollectError::UNKNOWN_BOOK)
}
