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

struct StoreScripts {
    collector: &'static str,
    reader: Option<&'static str>,
}

const fn scripts(store: Store) -> StoreScripts {
    match store {
        Store::Kindle => StoreScripts {
            collector: include_str!(
                "../../../../store-scripts/built/collect-kindle.js"
            ),
            reader: None,
        },
        Store::Kobo => StoreScripts {
            collector: include_str!(
                "../../../../store-scripts/built/collect-kobo.js"
            ),
            reader: Some(include_str!(
                "../../../../store-scripts/built/read-kobo.js"
            )),
        },
        Store::Honto => StoreScripts {
            collector: include_str!(
                "../../../../store-scripts/built/collect-honto.js"
            ),
            reader: Some(include_str!(
                "../../../../store-scripts/built/read-honto.js"
            )),
        },
    }
}

pub fn store_collector(store: Store) -> &'static str {
    scripts(store).collector
}

fn reader_source(store: Store) -> Option<&'static str> {
    scripts(store).reader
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
