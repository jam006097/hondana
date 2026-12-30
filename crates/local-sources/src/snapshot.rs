use std::path::Path;

use hondana_domain::Store;
use rusqlite::Connection;
use tempfile::TempDir;

use crate::LocalSourceError;

const COMPANION_SUFFIXES: [&str; 2] = ["-wal", "-shm"];

#[derive(Debug)]
pub struct Snapshot {
    _dir: TempDir,
    pub connection: Connection,
}

fn companion(path: &Path, suffix: &str) -> std::path::PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    std::path::PathBuf::from(name)
}

pub fn open_copy(path: &Path, store: Store) -> Result<Snapshot, LocalSourceError> {
    if !path.is_file() {
        return Err(LocalSourceError::NotFound(store));
    }
    let unreadable = |_| LocalSourceError::Unreadable(store);
    let dir = tempfile::tempdir().map_err(unreadable)?;
    let copy = dir.path().join("library.sqlite");
    std::fs::copy(path, &copy).map_err(unreadable)?;
    for suffix in COMPANION_SUFFIXES {
        let original = companion(path, suffix);
        if original.is_file() {
            std::fs::copy(&original, companion(&copy, suffix)).map_err(unreadable)?;
        }
    }
    let connection = Connection::open(&copy).map_err(|_| LocalSourceError::Unreadable(store))?;
    Ok(Snapshot { _dir: dir, connection })
}
