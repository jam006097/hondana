use hondana_domain::{
    Author, Edition, Holding, HoldingDraft, HttpsUrl, Percent, Store,
    StoreItemId, Title,
};
use serde::Deserialize;
use serde_json::Value;

use crate::reading_place::reading_place;

const RECENT_ORDER: &str = "recent";
const FORMAT: &str = "hondana-import";
const VERSION: u32 = 1;
const KINDLE_ORIGIN: &str = "https://read.amazon.co.jp";
const KOBO_ORIGIN: &str = "https://books.rakuten.co.jp";
const HONTO_ORIGIN: &str = "https://honto.jp";
const HONTO_ID_MAX_LENGTH: usize = 20;
const HALF: f64 = 0.5;
const ASIN_LENGTH: usize = 10;
const KINDLE_AUTHOR_SEPARATORS: [char; 1] = [':'];
const KOBO_AUTHOR_SEPARATORS: [char; 4] = ['/', '／', '、', ','];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportError {
    InvalidJson,
    UnknownFormat,
    UnsupportedVersion,
    UnknownStore,
    OriginMismatch,
}

impl core::fmt::Display for ImportError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let message = match self {
            Self::InvalidJson => "JSONとして読めませんでした",
            Self::UnknownFormat => "このアプリ用の取り込みデータではありません",
            Self::UnsupportedVersion => {
                "取り込みデータの版が違います。アプリを最新にしてください"
            }
            Self::UnknownStore => "対応していないストアです",
            Self::OriginMismatch => {
                "送り元のページとデータのストアが一致しません"
            }
        };
        f.write_str(message)
    }
}

impl std::error::Error for ImportError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportResult {
    pub store: Store,
    pub holdings: Vec<Holding>,
    pub skipped: usize,
}

impl ImportResult {
    pub fn samples(&self) -> usize {
        self.holdings.iter().filter(|h| h.is_sample()).count()
    }
}

#[derive(Deserialize)]
struct Envelope {
    format: String,
    version: u32,
    store: String,
    #[serde(default)]
    order: Option<String>,
    items: Vec<Value>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum AuthorsField {
    Text(String),
    List(Vec<String>),
}

fn separate_authors(written: &[String], separators: &[char]) -> Vec<Author> {
    written
        .iter()
        .flat_map(|names| names.split(separators))
        .filter_map(|name| Author::parse(name).ok())
        .collect()
}

pub(crate) fn authors_from_store(
    store: Store,
    written: &[String],
) -> Vec<Author> {
    match store {
        Store::Kindle => separate_authors(written, &KINDLE_AUTHOR_SEPARATORS),
        Store::Kobo | Store::Honto => {
            separate_authors(written, &KOBO_AUTHOR_SEPARATORS)
        }
    }
}

impl AuthorsField {
    fn into_authors(self, store: Store) -> Vec<Author> {
        let written = match self {
            Self::Text(text) => vec![text],
            Self::List(list) => list,
        };
        authors_from_store(store, &written)
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct KindleItem {
    asin: String,
    title: String,
    authors: Option<AuthorsField>,
    product_url: Option<String>,
    reader_url: Option<String>,
    percentage_read: Option<f64>,
    #[serde(default)]
    sample: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ListedItem {
    id: String,
    title: String,
    authors: Option<AuthorsField>,
    cover_url: Option<String>,
    #[serde(default)]
    sample: bool,
}

pub fn store_for_origin(origin: &str) -> Option<Store> {
    match origin {
        KINDLE_ORIGIN => Some(Store::Kindle),
        KOBO_ORIGIN => Some(Store::Kobo),
        HONTO_ORIGIN => Some(Store::Honto),
        _ => None,
    }
}

pub fn parse_from_store(
    store: Store,
    json: &str,
) -> Result<ImportResult, ImportError> {
    let result = parse_import(json)?;
    if result.store == store {
        Ok(result)
    } else {
        Err(ImportError::OriginMismatch)
    }
}

fn store_named(name: &str) -> Result<Store, ImportError> {
    match name {
        "kindle" => Ok(Store::Kindle),
        "kobo" => Ok(Store::Kobo),
        "honto" => Ok(Store::Honto),
        _ => Err(ImportError::UnknownStore),
    }
}

impl Envelope {
    fn open(json: &str) -> Result<Self, ImportError> {
        let envelope: Self =
            serde_json::from_str(json).map_err(|_| ImportError::InvalidJson)?;
        if envelope.format != FORMAT {
            Err(ImportError::UnknownFormat)
        } else if envelope.version != VERSION {
            Err(ImportError::UnsupportedVersion)
        } else {
            Ok(envelope)
        }
    }
}

fn holding_from(
    store: Store,
    item: Value,
    rank: Option<u32>,
) -> Option<Holding> {
    match store {
        Store::Kindle => kindle_holding(item, rank),
        Store::Kobo | Store::Honto => listed_holding(store, item, rank),
    }
}

pub fn parse_import(json: &str) -> Result<ImportResult, ImportError> {
    let envelope = Envelope::open(json)?;
    let store = store_named(&envelope.store)?;
    let total = envelope.items.len();
    let recent_order = envelope.order.as_deref() == Some(RECENT_ORDER);
    let holdings: Vec<Holding> = envelope
        .items
        .into_iter()
        .zip(0_u32..)
        .filter_map(|(item, place)| {
            holding_from(store, item, recent_order.then_some(place))
        })
        .collect();
    Ok(ImportResult {
        store,
        skipped: total.saturating_sub(holdings.len()),
        holdings,
    })
}

fn official_cover(store: Store, raw: Option<String>) -> Option<HttpsUrl> {
    raw.and_then(|r| HttpsUrl::parse(&r).ok())
        .filter(|url| store.is_official_cover(url))
}

fn kindle_reader(asin: &str, raw: Option<String>) -> Option<HttpsUrl> {
    raw.and_then(|r| HttpsUrl::parse(&r).ok())
        .filter(|url| {
            Store::Kindle.is_official_link(url) && url.as_str().ends_with(asin)
        })
        .or_else(|| HttpsUrl::parse(&reading_place(Store::Kindle, asin)).ok())
}

fn is_asin(raw: &str) -> bool {
    raw.len() == ASIN_LENGTH
        && raw
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
}

fn is_kobo_id(raw: &str) -> bool {
    !raw.is_empty() && raw.chars().all(|c| c.is_ascii_alphanumeric())
}

fn is_honto_id(raw: &str) -> bool {
    !raw.is_empty()
        && raw.len() <= HONTO_ID_MAX_LENGTH
        && raw.chars().all(|c| c.is_ascii_digit())
}

pub(crate) fn is_listed_id(store: Store, raw: &str) -> bool {
    match store {
        Store::Honto => is_honto_id(raw),
        Store::Kindle | Store::Kobo => is_kobo_id(raw),
    }
}

pub(crate) fn edition(sample: bool) -> Edition {
    if sample {
        Edition::Sample
    } else {
        Edition::Owned
    }
}

fn to_percent(raw: f64) -> Option<Percent> {
    let rounded = raw.round();
    (0_u8..=100)
        .find(|v| (f64::from(*v) - rounded).abs() < HALF)
        .and_then(|v| Percent::new(v).ok())
}

fn kindle_holding(raw: Value, recent_rank: Option<u32>) -> Option<Holding> {
    let item: KindleItem = serde_json::from_value(raw).ok()?;
    if !is_asin(&item.asin) {
        return None;
    }
    Holding::new(HoldingDraft {
        store: Store::Kindle,
        open_url: kindle_reader(&item.asin, item.reader_url)?,
        item_id: StoreItemId::parse(&item.asin).ok()?,
        title: Title::parse(&item.title).ok()?,
        authors: item
            .authors
            .map_or_else(Vec::new, |a| a.into_authors(Store::Kindle)),
        cover_url: official_cover(Store::Kindle, item.product_url),
        percent_read: item.percentage_read.and_then(to_percent),
        recent_rank,
        store_place: None,
        opened_here: false,
        edition: edition(item.sample),
    })
    .ok()
}

fn listed_holding(
    store: Store,
    raw: Value,
    recent_rank: Option<u32>,
) -> Option<Holding> {
    let item: ListedItem = serde_json::from_value(raw).ok()?;
    if !is_listed_id(store, &item.id) {
        return None;
    }
    Holding::new(HoldingDraft {
        store,
        open_url: HttpsUrl::parse(&reading_place(store, &item.id)).ok()?,
        item_id: StoreItemId::parse(&item.id).ok()?,
        title: Title::parse(&item.title).ok()?,
        authors: item
            .authors
            .map_or_else(Vec::new, |a| a.into_authors(store)),
        cover_url: official_cover(store, item.cover_url),
        percent_read: None,
        recent_rank,
        store_place: None,
        opened_here: false,
        edition: edition(item.sample),
    })
    .ok()
}
