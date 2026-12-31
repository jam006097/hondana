use hondana_domain::Store;

const KINDLE_READER_BASE: &str = "https://read.amazon.co.jp/?asin=";
const KOBO_LIBRARY: &str = "https://books.rakuten.co.jp/e-book/kobo/library/";
const HONTO_BOOKSHELF: &str = "https://honto.jp/my/shelf.html";

pub(crate) fn reading_place(store: Store, item_id: &str) -> String {
    match store {
        Store::Kindle => format!("{KINDLE_READER_BASE}{item_id}"),
        Store::Kobo => KOBO_LIBRARY.to_owned(),
        Store::Honto => HONTO_BOOKSHELF.to_owned(),
    }
}

fn former_sales_page(store: Store, item_id: &str) -> String {
    match store {
        Store::Kindle => format!("https://www.amazon.co.jp/dp/{item_id}"),
        Store::Kobo => format!("https://books.rakuten.co.jp/rk/{item_id}/"),
        Store::Honto => format!("https://honto.jp/ebook/pd_{item_id}.html"),
    }
}

pub(crate) fn instead_of_sales_page(
    store: Store,
    item_id: &str,
    saved: String,
) -> String {
    if saved == former_sales_page(store, item_id) {
        reading_place(store, item_id)
    } else {
        saved
    }
}
