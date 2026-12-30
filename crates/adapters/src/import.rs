use hondana_domain::{Author, Holding, HttpsUrl, Percent, Store, StoreItemId, Title};
use serde::Deserialize;
use serde_json::Value;

const FORMAT: &str = "hondana-import";
const VERSION: u32 = 1;
const KINDLE_ORIGIN: &str = "https://read.amazon.co.jp";
const KOBO_ORIGIN: &str = "https://books.rakuten.co.jp";
const KINDLE_PRODUCT_BASE: &str = "https://www.amazon.co.jp/dp/";
const HALF: f64 = 0.5;
const ASIN_LENGTH: usize = 10;
const KINDLE_COVER_HOSTS: [&str; 3] = ["media-amazon.com", "images-amazon.com", "ssl-images-amazon.com"];
const KINDLE_AUTHOR_SEPARATORS: [char; 1] = [':'];
const KOBO_AUTHOR_SEPARATORS: [char; 4] = ['/', '／', '、', ','];
const KOBO_LINK_HOST: &str = "books.rakuten.co.jp";
const KOBO_COVER_HOSTS: [&str; 2] = ["rakuten.co.jp", "kobo.com"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportError {
    InvalidJson,
    UnknownFormat,
    UnsupportedVersion,
    UnknownStore,
    UntrustedOrigin,
    OriginMismatch,
}

impl core::fmt::Display for ImportError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let message = match self {
            Self::InvalidJson => "JSONとして読めませんでした",
            Self::UnknownFormat => "このアプリ用の取り込みデータではありません",
            Self::UnsupportedVersion => "取り込みデータの版が違います。ブックマークレットを入れ直してください",
            Self::UnknownStore => "対応していないストアです",
            Self::UntrustedOrigin => "KindleかKoboのページ以外から届いたデータは受け取りません",
            Self::OriginMismatch => "送り元のページとデータのストアが一致しません",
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

#[derive(Deserialize)]
struct Envelope {
    format: String,
    version: u32,
    store: String,
    items: Vec<Value>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum AuthorsField {
    Text(String),
    List(Vec<String>),
}

impl AuthorsField {
    fn into_authors(self, separators: &[char]) -> Vec<Author> {
        let names: Vec<String> = match self {
            Self::Text(text) => text.split(separators).map(str::to_owned).collect(),
            Self::List(list) => list,
        };
        names.iter().filter_map(|name| Author::parse(name).ok()).collect()
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct KindleItem {
    asin: String,
    title: String,
    authors: Option<AuthorsField>,
    product_url: Option<String>,
    percentage_read: Option<f64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct KoboItem {
    id: String,
    title: String,
    authors: Option<AuthorsField>,
    url: String,
    cover_url: Option<String>,
}

pub fn store_for_origin(origin: &str) -> Option<Store> {
    match origin {
        KINDLE_ORIGIN => Some(Store::Kindle),
        KOBO_ORIGIN => Some(Store::Kobo),
        _ => None,
    }
}

pub fn parse_message(origin: &str, json: &str) -> Result<ImportResult, ImportError> {
    let sender = store_for_origin(origin).ok_or(ImportError::UntrustedOrigin)?;
    let result = parse_import(json)?;
    if result.store == sender {
        Ok(result)
    } else {
        Err(ImportError::OriginMismatch)
    }
}

pub fn parse_import(json: &str) -> Result<ImportResult, ImportError> {
    let envelope: Envelope = serde_json::from_str(json).map_err(|_| ImportError::InvalidJson)?;
    if envelope.format != FORMAT {
        return Err(ImportError::UnknownFormat);
    }
    if envelope.version != VERSION {
        return Err(ImportError::UnsupportedVersion);
    }
    let store = match envelope.store.as_str() {
        "kindle" => Store::Kindle,
        "kobo" => Store::Kobo,
        _ => return Err(ImportError::UnknownStore),
    };
    let total = envelope.items.len();
    let holdings: Vec<Holding> = envelope
        .items
        .into_iter()
        .filter_map(|item| match store {
            Store::Kindle => kindle_holding(item),
            Store::Kobo => kobo_holding(item),
        })
        .collect();
    Ok(ImportResult {
        store,
        skipped: total - holdings.len(),
        holdings,
    })
}

const KINDLE_LINK_HOST: &str = "www.amazon.co.jp";

pub(crate) fn link_allowed(store: Store, url: &HttpsUrl) -> bool {
    match store {
        Store::Kindle => host_allowed(url, &[KINDLE_LINK_HOST]),
        Store::Kobo => host_allowed(url, &[KOBO_LINK_HOST]),
    }
}

pub(crate) fn cover_allowed(store: Store, url: &HttpsUrl) -> bool {
    match store {
        Store::Kindle => host_allowed(url, &KINDLE_COVER_HOSTS),
        Store::Kobo => host_allowed(url, &KOBO_COVER_HOSTS),
    }
}

fn host_allowed(url: &HttpsUrl, suffixes: &[&str]) -> bool {
    let host = url.host();
    suffixes
        .iter()
        .any(|suffix| host == *suffix || host.ends_with(&format!(".{suffix}")))
}

fn allowed_url(raw: Option<String>, suffixes: &[&str]) -> Option<HttpsUrl> {
    raw.and_then(|r| HttpsUrl::parse(&r).ok())
        .filter(|url| host_allowed(url, suffixes))
}

fn is_asin(raw: &str) -> bool {
    raw.len() == ASIN_LENGTH && raw.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
}

fn to_percent(raw: f64) -> Option<Percent> {
    let rounded = raw.round();
    (0_u8..=100)
        .find(|v| (f64::from(*v) - rounded).abs() < HALF)
        .and_then(|v| Percent::new(v).ok())
}

fn kindle_holding(item: Value) -> Option<Holding> {
    let item: KindleItem = serde_json::from_value(item).ok()?;
    if !is_asin(&item.asin) {
        return None;
    }
    Some(Holding {
        store: Store::Kindle,
        open_url: HttpsUrl::parse(&format!("{KINDLE_PRODUCT_BASE}{}", item.asin)).ok()?,
        item_id: StoreItemId::parse(&item.asin).ok()?,
        title: Title::parse(&item.title).ok()?,
        authors: item
            .authors
            .map_or_else(Vec::new, |a| a.into_authors(&KINDLE_AUTHOR_SEPARATORS)),
        cover_url: allowed_url(item.product_url, &KINDLE_COVER_HOSTS),
        percent_read: item.percentage_read.and_then(to_percent),
    })
}

fn kobo_holding(item: Value) -> Option<Holding> {
    let item: KoboItem = serde_json::from_value(item).ok()?;
    if item.id.is_empty() || !item.id.chars().all(|c| c.is_ascii_alphanumeric()) {
        return None;
    }
    Some(Holding {
        store: Store::Kobo,
        open_url: allowed_url(Some(item.url), &[KOBO_LINK_HOST])?,
        item_id: StoreItemId::parse(&item.id).ok()?,
        title: Title::parse(&item.title).ok()?,
        authors: item
            .authors
            .map_or_else(Vec::new, |a| a.into_authors(&KOBO_AUTHOR_SEPARATORS)),
        cover_url: allowed_url(item.cover_url, &KOBO_COVER_HOSTS),
        percent_read: None,
    })
}
