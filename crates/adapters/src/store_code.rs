use hondana_domain::Store;

pub fn store_code(store: Store) -> &'static str {
    match store {
        Store::Kindle => "kindle",
        Store::Kobo => "kobo",
        Store::Honto => "honto",
    }
}

pub fn store_from_code(code: &str) -> Option<Store> {
    Store::ALL
        .into_iter()
        .find(|store| store_code(*store) == code)
}
