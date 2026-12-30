mod kindle;
mod kobo;
mod snapshot;

use std::path::{Path, PathBuf};

pub use kindle::read_kindle_mac;
pub use kobo::read_kobo_desktop;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalPaths {
    pub kindle: PathBuf,
    pub kobo: PathBuf,
}

const MAC_KINDLE_PATH: &str = "Library/Containers/com.amazon.Lassen/Data/Library/Protected/BookData.sqlite";
const MAC_KOBO_PATH: &str = "Library/Application Support/Kobo/Kobo Desktop Edition/Kobo.sqlite";

pub fn mac_paths(home: &Path) -> LocalPaths {
    LocalPaths {
        kindle: home.join(MAC_KINDLE_PATH),
        kobo: home.join(MAC_KOBO_PATH),
    }
}

pub use error::LocalSourceError;

use hondana_adapters::desktop::LocalScanResult;
use hondana_domain::Store;

pub fn scan(paths: &LocalPaths) -> Vec<LocalScanResult> {
    let kindle = read_kindle_mac(&paths.kindle).map_err(|e| e.to_string());
    let kobo = read_kobo_desktop(&paths.kobo).map_err(|e| e.to_string());
    vec![
        LocalScanResult {
            store: Store::Kindle,
            outcome: kindle,
        },
        LocalScanResult {
            store: Store::Kobo,
            outcome: kobo,
        },
    ]
}

mod error {
    use hondana_domain::Store;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum LocalSourceError {
        NotFound(Store),
        Unreadable(Store),
    }

    impl core::fmt::Display for LocalSourceError {
        fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
            match self {
                Self::NotFound(store) => write!(
                    f,
                    "このパソコンに{}アプリの本棚データが見つかりませんでした",
                    store.label()
                ),
                Self::Unreadable(store) => write!(
                    f,
                    "{}アプリの本棚データを読めませんでした。アプリの更新で形が変わった可能性があります",
                    store.label()
                ),
            }
        }
    }

    impl std::error::Error for LocalSourceError {}
}
