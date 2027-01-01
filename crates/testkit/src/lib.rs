use hondana_domain::{
    Author, DomainError, Edition, Holding, HoldingDraft, HttpsUrl, Library,
    Percent, Store, StoreItemId, Title,
};

pub fn shelf(
    books: impl IntoIterator<Item = HoldingBuilder>,
) -> Result<Library, DomainError> {
    let books = books
        .into_iter()
        .map(HoldingBuilder::build)
        .collect::<Result<Vec<Holding>, _>>()?;
    let mut library = Library::default();
    for store in Store::ALL {
        library.replace_store(store, books.clone());
    }
    Ok(library)
}

#[derive(Debug, Clone)]
pub struct HoldingBuilder {
    store: Store,
    id: String,
    title: String,
    authors: Vec<String>,
    cover: Option<String>,
    percent: Option<u8>,
    recent: Option<u32>,
    edition: Edition,
    open_url: String,
}

pub fn kindle(asin: &str, title: &str) -> HoldingBuilder {
    HoldingBuilder::new(
        Store::Kindle,
        asin,
        title,
        format!("https://read.amazon.co.jp/?asin={asin}"),
    )
}

pub fn trip_volume(n: u32) -> HoldingBuilder {
    kindle(&format!("B{n}"), &format!("架空の旅 {n}")).authors(&["山田"])
}

pub fn kobo(id: &str, title: &str) -> HoldingBuilder {
    HoldingBuilder::new(
        Store::Kobo,
        id,
        title,
        String::from("https://books.rakuten.co.jp/e-book/kobo/library/"),
    )
}

pub fn honto(id: &str, title: &str) -> HoldingBuilder {
    HoldingBuilder::new(
        Store::Honto,
        id,
        title,
        String::from("https://honto.jp/my.html"),
    )
}

impl HoldingBuilder {
    fn new(store: Store, id: &str, title: &str, open_url: String) -> Self {
        Self {
            store,
            id: id.to_owned(),
            title: title.to_owned(),
            authors: Vec::new(),
            cover: None,
            percent: None,
            recent: None,
            edition: Edition::Owned,
            open_url,
        }
    }

    #[must_use]
    pub fn authors(mut self, names: &[&str]) -> Self {
        self.authors = names.iter().map(|name| (*name).to_owned()).collect();
        self
    }

    #[must_use]
    pub fn cover(mut self, url: &str) -> Self {
        self.cover = Some(url.to_owned());
        self
    }

    #[must_use]
    pub fn percent(mut self, value: u8) -> Self {
        self.percent = Some(value);
        self
    }

    #[must_use]
    pub fn recent(mut self, rank: u32) -> Self {
        self.recent = Some(rank);
        self
    }

    #[must_use]
    pub fn sample(mut self) -> Self {
        self.edition = Edition::Sample;
        self
    }

    pub fn build(self) -> Result<Holding, DomainError> {
        Holding::new(HoldingDraft {
            store: self.store,
            item_id: StoreItemId::parse(&self.id)?,
            title: Title::parse(&self.title)?,
            authors: self
                .authors
                .iter()
                .map(|name| Author::parse(name))
                .collect::<Result<_, _>>()?,
            cover_url: self
                .cover
                .as_deref()
                .map(HttpsUrl::parse)
                .transpose()?,
            percent_read: self.percent.map(Percent::new).transpose()?,
            open_url: HttpsUrl::parse(&self.open_url)?,
            recent_rank: self.recent,
            store_place: None,
            opened_here: false,
            edition: self.edition,
        })
    }
}
