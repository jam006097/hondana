use hondana_domain::Store;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BookOpening {
    Direct,
    ThroughShelf,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReaderHost {
    Exactly(&'static str),
    EndingWith(&'static str),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadingPlace {
    EachBook(&'static str),
    Shelf,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListShape {
    Kindle,
    Listed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdShape {
    Digits,
    Letters,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StoreProfile {
    pub code: &'static str,
    pub window: &'static str,
    pub reader_window: &'static str,
    pub origin: &'static str,
    pub library_page: &'static str,
    pub login_pages: &'static [&'static str],
    pub reading_pages: &'static [&'static str],
    pub reader_host: ReaderHost,
    pub reading_place: ReadingPlace,
    pub sales_page: (&'static str, &'static str),
    pub author_separators: &'static [char],
    pub list_shape: ListShape,
    pub id_shape: IdShape,
    pub opening: BookOpening,
}

const KINDLE: StoreProfile = StoreProfile {
    code: "kindle",
    window: "store-kindle",
    reader_window: "store-kindle-reader",
    origin: "https://read.amazon.co.jp",
    library_page: "https://read.amazon.co.jp/kindle-library",
    login_pages: &[
        "https://read.amazon.co.jp/landing",
        "https://www.amazon.co.jp/ap/",
    ],
    reading_pages: &[
        "https://read.amazon.co.jp/?asin=",
        "https://read.amazon.co.jp/manga/",
    ],
    reader_host: ReaderHost::Exactly("read.amazon.co.jp"),
    reading_place: ReadingPlace::EachBook("https://read.amazon.co.jp/?asin="),
    sales_page: ("https://www.amazon.co.jp/dp/", ""),
    author_separators: &[':'],
    list_shape: ListShape::Kindle,
    id_shape: IdShape::Letters,
    opening: BookOpening::Direct,
};

const KOBO: StoreProfile = StoreProfile {
    code: "kobo",
    window: "store-kobo",
    reader_window: "store-kobo-reader",
    origin: "https://books.rakuten.co.jp",
    library_page: "https://books.rakuten.co.jp/e-book/kobo/library/",
    login_pages: &["https://login.account.rakuten.com/"],
    reading_pages: &[],
    reader_host: ReaderHost::EndingWith(".kobo.com"),
    reading_place: ReadingPlace::Shelf,
    sales_page: ("https://books.rakuten.co.jp/rk/", "/"),
    author_separators: &['/', '／', '、', ','],
    list_shape: ListShape::Listed,
    id_shape: IdShape::Letters,
    opening: BookOpening::ThroughShelf,
};

const HONTO: StoreProfile = StoreProfile {
    code: "honto",
    window: "store-honto",
    reader_window: "store-honto-reader",
    origin: "https://honto.jp",
    library_page: "https://honto.jp/my/shelf.html",
    login_pages: &["https://honto.jp/reg/login"],
    reading_pages: &[],
    reader_host: ReaderHost::EndingWith(".web-viewer.honto.jp"),
    reading_place: ReadingPlace::Shelf,
    sales_page: ("https://honto.jp/ebook/pd_", ".html"),
    author_separators: &['/', '／', '、', ','],
    list_shape: ListShape::Listed,
    id_shape: IdShape::Digits,
    opening: BookOpening::ThroughShelf,
};

pub const fn profile(store: Store) -> StoreProfile {
    match store {
        Store::Kindle => KINDLE,
        Store::Kobo => KOBO,
        Store::Honto => HONTO,
    }
}
