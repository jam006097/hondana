use crate::{Author, HttpsUrl, Percent, StoreItemId, Title, normalize_text};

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
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Holding {
    pub store: Store,
    pub item_id: StoreItemId,
    pub title: Title,
    pub authors: Vec<Author>,
    pub cover_url: Option<HttpsUrl>,
    pub percent_read: Option<Percent>,
    pub open_url: HttpsUrl,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DedupeKey(String);

const KEY_SEPARATOR: char = '\u{1F}';

pub fn dedupe_key(holding: &Holding) -> DedupeKey {
    let first_author = holding
        .authors
        .first()
        .map_or_else(String::new, |a| normalize_text(a.as_str()));
    DedupeKey(format!(
        "{}{KEY_SEPARATOR}{first_author}",
        normalize_text(holding.title.as_str())
    ))
}
