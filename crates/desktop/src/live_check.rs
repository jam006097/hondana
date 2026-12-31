use std::io::Write;
use std::time::Duration;

use hondana_adapters::desktop::{
    READER_LOOK_SCRIPT, judge_reader_look, parse_store_code, reader_window_label, store_code,
};
use hondana_adapters::parse_from_store;
use hondana_domain::Store;
use tauri::{AppHandle, Manager};

use crate::{WhenStuck, ask_page, open_in_reader, open_kindle_book, read_store};

const STORES_TO_CHECK: &str = "HONDANA_LIVE_CHECK";
const START_AFTER: Duration = Duration::from_secs(5);
const READER_SETTLES_IN: Duration = Duration::from_secs(12);

fn report(line: &str) {
    let _written = writeln!(std::io::stdout(), "live-check {line}");
}

pub fn start_if_asked(app: &AppHandle) {
    let Ok(stores) = std::env::var(STORES_TO_CHECK) else {
        return;
    };
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(START_AFTER).await;
        let mut failures = 0;
        for name in stores.split_whitespace() {
            let outcome = match parse_store_code(name) {
                Ok(store) => check(&app, store).await,
                Err(error) => Err(error.to_string()),
            };
            match outcome {
                Ok(()) => report(&format!("{name} ok")),
                Err(reason) => {
                    failures = 1;
                    report(&format!("{name} FAILED {reason}"));
                }
            }
        }
        app.exit(failures);
    });
}

async fn check(app: &AppHandle, store: Store) -> Result<(), String> {
    let code = store_code(store);
    let payload = read_store(app, code, WhenStuck::StayQuiet)
        .await
        .map_err(|error| error.to_string())?;
    let found = parse_from_store(store, &payload).map_err(|error| error.to_string())?;
    let ordered = found.holdings.iter().filter(|h| h.recent_rank().is_some()).count();
    report(&format!(
        "{code} books={} samples={} marked={} skipped={} ordered={ordered}",
        found.holdings.len(),
        found.samples(),
        found.holdings.iter().filter(|h| h.marked_by_store()).count(),
        found.skipped
    ));
    let book = found
        .holdings
        .iter()
        .find(|h| !h.is_sample())
        .ok_or("no book to open")?;
    match store {
        Store::Kindle => open_kindle_book(app.clone(), book.open_url().as_str().to_owned()).await,
        Store::Kobo | Store::Honto => {
            open_in_reader(app.clone(), code.to_owned(), book.item_id().as_str().to_owned()).await
        }
    }
    .map_err(|error| error.to_string())?;
    tokio::time::sleep(READER_SETTLES_IN).await;
    let window = app
        .get_webview_window(reader_window_label(store))
        .ok_or("reader window is gone")?;
    let look = ask_page(&window, READER_LOOK_SCRIPT)
        .await
        .map_err(|error| error.to_string())?;
    let visible = window.is_visible().unwrap_or_default();
    report(&format!("{code} reader visible={visible} {look}"));
    if !visible {
        return Err(String::from("reader window is hidden"));
    }
    judge_reader_look(store, &look).map_err(str::to_owned)
}
