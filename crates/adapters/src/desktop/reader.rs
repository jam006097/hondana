use hondana_domain::{HttpsUrl, Store};
use serde::Deserialize;

const READER_LOADED: &str = "complete";
const KINDLE_SHELF: &str = "/kindle-library";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReaderErrand {
    WarmUp,
    OpenABook,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReaderWindowMove {
    LeaveAsIs,
    ReturnToLibrary,
}

pub fn reader_window_move(
    errand: ReaderErrand,
    at_library: bool,
) -> ReaderWindowMove {
    match errand {
        ReaderErrand::OpenABook if !at_library => {
            ReaderWindowMove::ReturnToLibrary
        }
        ReaderErrand::OpenABook | ReaderErrand::WarmUp => {
            ReaderWindowMove::LeaveAsIs
        }
    }
}

#[derive(Deserialize)]
struct ReaderLook {
    origin: String,
    path: String,
    ready: String,
    drawn: u32,
}

fn is_reader(store: Store, host: &str, path: &str) -> bool {
    match store {
        Store::Kindle => {
            host == "read.amazon.co.jp" && !path.starts_with(KINDLE_SHELF)
        }
        Store::Kobo => host.ends_with(".kobo.com"),
        Store::Honto => host.ends_with(".web-viewer.honto.jp"),
    }
}

pub fn judge_reader_look(store: Store, raw: &str) -> Result<(), &'static str> {
    let text: String = serde_json::from_str(raw)
        .map_err(|_| "リーダーの様子を読めませんでした")?;
    let look: ReaderLook = serde_json::from_str(&text)
        .map_err(|_| "リーダーの様子を読めませんでした")?;
    let arrived = HttpsUrl::parse(&look.origin)
        .is_ok_and(|url| is_reader(store, url.host(), &look.path));
    if !arrived {
        Err("公式のリーダーではないページに着きました")
    } else if look.ready != READER_LOADED {
        Err("リーダーの読み込みが終わっていません")
    } else if look.drawn == 0 {
        Err("リーダーに本のページが描かれていません")
    } else {
        Ok(())
    }
}
