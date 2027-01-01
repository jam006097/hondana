use crate::decoration::full_version_title;
use crate::error::DomainError;
use crate::values::{Author, HttpsUrl, Percent, StoreItemId, Title};

const KINDLE_READER_HOST: &str = "read.amazon.co.jp";
const KINDLE_COVER_HOSTS: [&str; 3] = [
    "media-amazon.com",
    "images-amazon.com",
    "ssl-images-amazon.com",
];
const KOBO_LIBRARY: &str = "https://books.rakuten.co.jp/e-book/kobo/library/";
const KOBO_COVER_HOSTS: [&str; 3] = ["rakuten.co.jp", "r10s.jp", "kobo.com"];
const HONTO_BOOKSHELF: &str = "https://honto.jp/my";
const HONTO_COVER_HOSTS: [&str; 1] = ["honto.jp"];

fn host_within(url: &HttpsUrl, domains: &[&str]) -> bool {
    let host = url.host();
    domains.iter().any(|domain| {
        host == *domain
            || host
                .strip_suffix(domain)
                .is_some_and(|rest| rest.ends_with('.'))
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Store {
    Kindle,
    Kobo,
    Honto,
}

impl Store {
    pub const ALL: [Self; 3] = [Self::Kindle, Self::Kobo, Self::Honto];

    pub fn label(self) -> &'static str {
        match self {
            Self::Kindle => "Kindle",
            Self::Kobo => "楽天Kobo",
            Self::Honto => "honto",
        }
    }

    pub fn is_official_link(self, url: &HttpsUrl) -> bool {
        match self {
            Self::Kindle => url.host() == KINDLE_READER_HOST,
            Self::Kobo => url.as_str().starts_with(KOBO_LIBRARY),
            Self::Honto => url.as_str().starts_with(HONTO_BOOKSHELF),
        }
    }

    pub fn is_official_cover(self, url: &HttpsUrl) -> bool {
        match self {
            Self::Kindle => host_within(url, &KINDLE_COVER_HOSTS),
            Self::Kobo => host_within(url, &KOBO_COVER_HOSTS),
            Self::Honto => host_within(url, &HONTO_COVER_HOSTS),
        }
    }
}

pub fn official_store_link(raw: &str) -> Option<HttpsUrl> {
    HttpsUrl::parse(raw).ok().filter(|url| {
        Store::ALL.iter().any(|store| store.is_official_link(url))
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Edition {
    #[default]
    Owned,
    Sample,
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
    pub recent_rank: Option<u32>,
    pub store_place: Option<u32>,
    pub opened_here: bool,
    pub edition: Edition,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Holding {
    draft: HoldingDraft,
    titled_as_sample: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Standing {
    pub(crate) recent_rank: Option<u32>,
    pub(crate) store_place: Option<u32>,
    pub(crate) opened_here: bool,
}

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
        Ok(Self {
            titled_as_sample: full_version_title(draft.title.as_str())
                .is_some(),
            draft,
        })
    }

    pub fn store(&self) -> Store {
        self.draft.store
    }

    pub fn item_id(&self) -> &StoreItemId {
        &self.draft.item_id
    }

    pub fn title(&self) -> &Title {
        &self.draft.title
    }

    pub fn authors(&self) -> &[Author] {
        &self.draft.authors
    }

    pub fn cover_url(&self) -> Option<&HttpsUrl> {
        self.draft.cover_url.as_ref()
    }

    pub fn percent_read(&self) -> Option<Percent> {
        self.draft.percent_read
    }

    pub fn open_url(&self) -> &HttpsUrl {
        &self.draft.open_url
    }

    pub fn recent_rank(&self) -> Option<u32> {
        self.draft.recent_rank
    }

    pub fn store_place(&self) -> Option<u32> {
        self.draft.store_place
    }

    pub fn opened_here(&self) -> bool {
        self.draft.opened_here
    }

    pub fn marked_by_store(&self) -> bool {
        self.draft.edition == Edition::Sample
    }

    pub fn is_sample(&self) -> bool {
        self.titled_as_sample || self.marked_by_store()
    }

    pub(crate) fn standing(&self) -> Standing {
        Standing {
            recent_rank: self.draft.recent_rank,
            store_place: self.draft.store_place,
            opened_here: self.draft.opened_here,
        }
    }

    #[must_use]
    pub(crate) fn standing_at(mut self, standing: Standing) -> Self {
        self.set_standing(standing);
        self
    }

    pub(crate) fn set_standing(&mut self, standing: Standing) {
        self.draft.recent_rank = standing.recent_rank;
        self.draft.store_place = standing.store_place;
        self.draft.opened_here = standing.opened_here;
    }

    pub(crate) fn set_rank(&mut self, rank: u32) {
        self.draft.recent_rank = Some(rank);
    }
}
