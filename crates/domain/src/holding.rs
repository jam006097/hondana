use crate::{Author, DomainError, HttpsUrl, Percent, StoreItemId, Title, normalize_text};

const KINDLE_LINK_HOSTS: [&str; 1] = ["www.amazon.co.jp"];
const KINDLE_COVER_HOSTS: [&str; 3] = ["media-amazon.com", "images-amazon.com", "ssl-images-amazon.com"];
const KOBO_LINK_HOSTS: [&str; 1] = ["books.rakuten.co.jp"];
const KOBO_COVER_HOSTS: [&str; 2] = ["rakuten.co.jp", "kobo.com"];

fn host_within(url: &HttpsUrl, domains: &[&str]) -> bool {
    let host = url.host();
    domains
        .iter()
        .any(|domain| host == *domain || host.strip_suffix(domain).is_some_and(|rest| rest.ends_with('.')))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Store {
    Kindle,
    Kobo,
}

impl Store {
    pub const ALL: [Self; 2] = [Self::Kindle, Self::Kobo];

    pub fn label(self) -> &'static str {
        match self {
            Self::Kindle => "Kindle",
            Self::Kobo => "楽天Kobo",
        }
    }

    pub fn is_official_link(self, url: &HttpsUrl) -> bool {
        match self {
            Self::Kindle => KINDLE_LINK_HOSTS.contains(&url.host()),
            Self::Kobo => KOBO_LINK_HOSTS.contains(&url.host()),
        }
    }

    pub fn is_official_cover(self, url: &HttpsUrl) -> bool {
        match self {
            Self::Kindle => host_within(url, &KINDLE_COVER_HOSTS),
            Self::Kobo => host_within(url, &KOBO_COVER_HOSTS),
        }
    }
}

pub fn official_store_link(raw: &str) -> Option<HttpsUrl> {
    HttpsUrl::parse(raw)
        .ok()
        .filter(|url| Store::ALL.iter().any(|store| store.is_official_link(url)))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HoldingDraft {
    pub store: Store,
    pub item_id: StoreItemId,
    pub title: Title,
    pub authors: Vec<Author>,
    pub cover_url: Option<HttpsUrl>,
    pub percent_read: Option<Percent>,
    pub open_url: HttpsUrl,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Holding(HoldingDraft);

impl Holding {
    pub fn new(draft: HoldingDraft) -> Result<Self, DomainError> {
        if !draft.store.is_official_link(&draft.open_url) {
            return Err(DomainError::ForeignLink);
        }
        if draft
            .cover_url
            .as_ref()
            .is_some_and(|cover| !draft.store.is_official_cover(cover))
        {
            return Err(DomainError::ForeignCover);
        }
        Ok(Self(draft))
    }

    pub fn store(&self) -> Store {
        self.0.store
    }

    pub fn item_id(&self) -> &StoreItemId {
        &self.0.item_id
    }

    pub fn title(&self) -> &Title {
        &self.0.title
    }

    pub fn authors(&self) -> &[Author] {
        &self.0.authors
    }

    pub fn cover_url(&self) -> Option<&HttpsUrl> {
        self.0.cover_url.as_ref()
    }

    pub fn percent_read(&self) -> Option<Percent> {
        self.0.percent_read
    }

    pub fn open_url(&self) -> &HttpsUrl {
        &self.0.open_url
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DedupeKey(String);

const KEY_SEPARATOR: char = '\u{1F}';

pub fn dedupe_key(holding: &Holding) -> DedupeKey {
    let first_author = holding
        .authors()
        .first()
        .map_or_else(String::new, |a| normalize_text(a.as_str()));
    DedupeKey(format!(
        "{}{KEY_SEPARATOR}{first_author}",
        normalize_text(holding.title().as_str())
    ))
}
