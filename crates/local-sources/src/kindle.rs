use std::io::Cursor;
use std::path::Path;

use hondana_domain::Store;
use serde_json::{Value, json};

use crate::LocalSourceError;
use crate::snapshot::open_copy;

const STORE_BOOK_PREFIX: &str = "A:";
const ASIN_END: char = '-';
const AUTHOR_KEY_PART: &str = "author";
const QUERY: &str = "SELECT ZBOOKID, ZDISPLAYTITLE, ZSYNCMETADATAATTRIBUTES FROM ZBOOK";

fn asin_from_book_id(book_id: &str) -> Option<&str> {
    let rest = book_id.strip_prefix(STORE_BOOK_PREFIX)?;
    rest.split(ASIN_END).next().filter(|asin| !asin.is_empty())
}

fn names_in(value: &plist::Value) -> Vec<String> {
    match value {
        plist::Value::String(name) => vec![name.clone()],
        plist::Value::Array(items) => items.iter().flat_map(names_in).collect(),
        _ => Vec::new(),
    }
}

fn find_authors(value: &plist::Value) -> Vec<String> {
    match value {
        plist::Value::Dictionary(dict) => dict
            .iter()
            .find(|(key, _)| key.to_lowercase().contains(AUTHOR_KEY_PART))
            .map_or_else(
                || dict.values().flat_map(find_authors).collect(),
                |(_, found)| names_in(found),
            ),
        plist::Value::Array(items) => items.iter().flat_map(find_authors).collect(),
        _ => Vec::new(),
    }
}

fn authors_from_attributes(attributes: Option<&[u8]>) -> Vec<String> {
    attributes
        .and_then(|bytes| plist::Value::from_reader(Cursor::new(bytes)).ok())
        .map(|value| find_authors(&value))
        .unwrap_or_default()
}

pub fn read_kindle_mac(path: &Path) -> Result<String, LocalSourceError> {
    let unreadable = |_| LocalSourceError::Unreadable(Store::Kindle);
    let snapshot = open_copy(path, Store::Kindle)?;
    let mut statement = snapshot.connection.prepare(QUERY).map_err(unreadable)?;
    let rows = statement
        .query_map([], |row| {
            Ok((
                row.get::<_, Option<String>>(0)?,
                row.get::<_, Option<String>>(1)?,
                row.get::<_, Option<Vec<u8>>>(2)?,
            ))
        })
        .map_err(unreadable)?;
    let mut items: Vec<Value> = Vec::new();
    for row in rows {
        let (book_id, title, attributes) = row.map_err(unreadable)?;
        let Some(asin) = book_id.as_deref().and_then(asin_from_book_id) else {
            continue;
        };
        items.push(json!({
            "asin": asin,
            "title": title.unwrap_or_default(),
            "authors": authors_from_attributes(attributes.as_deref()),
        }));
    }
    Ok(json!({ "format": "hondana-import", "version": 1, "store": "kindle", "items": items }).to_string())
}
