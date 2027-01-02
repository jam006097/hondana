use hondana_domain::Store;

use crate::store_profile::profile;

pub fn store_code(store: Store) -> &'static str {
    profile(store).code
}

pub fn store_from_code(code: &str) -> Option<Store> {
    Store::ALL
        .into_iter()
        .find(|store| store_code(*store) == code)
}
