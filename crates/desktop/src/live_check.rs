use std::io::Write;
use std::time::Duration;

use hondana_adapters::desktop::{
    READER_LOOK_SCRIPT, judge_reader_look, parse_store_code,
    reader_window_label, store_code, store_window_label,
};
use hondana_adapters::{ImportResult, parse_from_store};
use hondana_domain::{Holding, Store};
use tauri::{AppHandle, Manager};

use crate::{
    CollectError, ask_page, open_in_reader, open_kindle_book, read_store,
    starts_signed_out,
};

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
            if let Err(reason) = check_named(&app, name).await {
                failures = 1;
                report(&format!("{name} FAILED {reason}"));
            } else {
                report(&format!("{name} ok"));
            }
        }
        app.exit(failures);
    });
}

async fn check_named(app: &AppHandle, name: &str) -> Result<(), String> {
    let store = parse_store_code(name).map_err(|error| error.to_string())?;
    if starts_signed_out() {
        return asks_to_log_in(app, store).await;
    }
    let found = read_shelf(app, store).await?;
    report_shelf(store, &found);
    let book = found
        .holdings
        .iter()
        .find(|holding| !holding.is_sample())
        .ok_or("no book to open")?;
    open(app, book).await.map_err(|error| error.to_string())?;
    tokio::time::sleep(READER_SETTLES_IN).await;
    judge_reader(app, store).await
}

async fn asks_to_log_in(app: &AppHandle, store: Store) -> Result<(), String> {
    match read_store(app, store_code(store)).await {
        Err(CollectError::LoginNeeded(asked)) if asked == store => {}
        Err(other) => return Err(format!("said instead: {other}")),
        Ok(_) => return Err(String::from("read a shelf without a login")),
    }
    app.get_webview_window(store_window_label(store))
        .is_some_and(|window| window.is_visible().unwrap_or_default())
        .then_some(())
        .ok_or_else(|| String::from("the login window is hidden"))
}

async fn read_shelf(
    app: &AppHandle,
    store: Store,
) -> Result<ImportResult, String> {
    let payload = read_store(app, store_code(store))
        .await
        .map_err(|error| error.to_string())?;
    parse_from_store(store, &payload).map_err(|error| error.to_string())
}

fn report_shelf(store: Store, found: &ImportResult) {
    let count = |wanted: fn(&Holding) -> bool| {
        found.holdings.iter().filter(|h| wanted(h)).count()
    };
    report(&format!(
        "{} books={} samples={} marked={} skipped={} ordered={}",
        store_code(store),
        found.holdings.len(),
        found.samples(),
        count(Holding::marked_by_store),
        found.skipped,
        count(|holding| holding.recent_rank().is_some()),
    ));
}

async fn open(app: &AppHandle, book: &Holding) -> Result<(), CollectError> {
    let app = app.clone();
    let store = book.store();
    match store {
        Store::Kindle => {
            open_kindle_book(app, book.open_url().as_str().to_owned()).await
        }
        Store::Kobo | Store::Honto => {
            let id = book.item_id().as_str().to_owned();
            open_in_reader(app, store_code(store).to_owned(), id).await
        }
    }
}

async fn judge_reader(app: &AppHandle, store: Store) -> Result<(), String> {
    let window = app
        .get_webview_window(reader_window_label(store))
        .ok_or("reader window is gone")?;
    let look = ask_page(&window, READER_LOOK_SCRIPT)
        .await
        .map_err(|error| error.to_string())?;
    let visible = window.is_visible().unwrap_or_default();
    let code = store_code(store);
    report(&format!("{code} reader visible={visible} {look}"));
    if visible {
        judge_reader_look(store, &look).map_err(str::to_owned)
    } else {
        Err(String::from("reader window is hidden"))
    }
}
