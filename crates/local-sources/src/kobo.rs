use std::path::Path;

use hondana_domain::Store;
use serde_json::{Value, json};

use crate::LocalSourceError;
use crate::snapshot::open_copy;

const PRODUCT_BASE: &str = "https://books.rakuten.co.jp/rk/";
const QUERY: &str = "SELECT CrossRevisionId, Title, Attribution FROM content \
     WHERE ContentType = 6 AND Accessibility = 1 AND (___UserID IS NULL OR ___UserID <> 'removed')";

pub fn read_kobo_desktop(path: &Path) -> Result<String, LocalSourceError> {
    let unreadable = |_| LocalSourceError::Unreadable(Store::Kobo);
    let snapshot = open_copy(path, Store::Kobo)?;
    let mut statement = snapshot.connection.prepare(QUERY).map_err(unreadable)?;
    let rows = statement
        .query_map([], |row| {
            Ok((
                row.get::<_, Option<String>>(0)?,
                row.get::<_, Option<String>>(1)?,
                row.get::<_, Option<String>>(2)?,
            ))
        })
        .map_err(unreadable)?;
    let mut items: Vec<Value> = Vec::new();
    for row in rows {
        let (cross_revision, title, attribution) = row.map_err(unreadable)?;
        let Some(id) = cross_revision.map(|raw| raw.replace('-', "")) else {
            continue;
        };
        items.push(json!({
            "id": id,
            "title": title.unwrap_or_default(),
            "authors": attribution.unwrap_or_default(),
            "url": format!("{PRODUCT_BASE}{id}/"),
        }));
    }
    Ok(json!({ "format": "hondana-import", "version": 1, "store": "kobo", "items": items }).to_string())
}
