use hondana_domain::Store;

use crate::store_profile::{ReadingPlace, profile};

pub(crate) fn reading_place(store: Store, item_id: &str) -> String {
    let shown = profile(store);
    match shown.reading_place {
        ReadingPlace::EachBook(base) => format!("{base}{item_id}"),
        ReadingPlace::Shelf => shown.library_page.to_owned(),
    }
}

fn former_sales_page(store: Store, item_id: &str) -> String {
    let (before, after) = profile(store).sales_page;
    format!("{before}{item_id}{after}")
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
