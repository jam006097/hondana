#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::time::Duration;

use hondana_adapters::desktop::{
    CollectError, CollectWait, LibraryWait, PAGE_STATE_SCRIPT, PROBE_SCRIPT, Step, library_page_url, parse_store_code,
    read_page_state, read_probe, store_collector, store_origin_matches, store_window_label,
};
use hondana_adapters::presenter::StoreWindow;
use hondana_domain::{Store, official_store_link};
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

const POLL_INTERVAL: Duration = Duration::from_millis(500);
const PAGE_REPLY_LIMIT: Duration = Duration::from_secs(5);
const LOGIN_WINDOW_SIZE: (f64, f64) = (1000.0, 800.0);
const FAILED_TO_START: i32 = 1;

fn window_failure(error: impl std::fmt::Display) -> CollectError {
    CollectError::Window(error.to_string())
}

#[tauri::command]
fn open_store_page(url: &str) -> Result<(), CollectError> {
    let link = official_store_link(url).ok_or(CollectError::NotAStorePage)?;
    tauri_plugin_opener::open_url(link.as_str(), None::<&str>).map_err(window_failure)
}

fn store_window(app: &AppHandle, store: Store) -> Result<WebviewWindow, CollectError> {
    if let Some(window) = app.get_webview_window(store_window_label(store)) {
        return Ok(window);
    }
    let start = library_page_url(store).parse().map_err(window_failure)?;
    let (width, height) = LOGIN_WINDOW_SIZE;
    WebviewWindowBuilder::new(app, store_window_label(store), WebviewUrl::External(start))
        .title(StoreWindow::title(store))
        .inner_size(width, height)
        .build()
        .map_err(window_failure)
}

#[tauri::command]
async fn open_store_window(app: AppHandle, store: String) -> Result<(), CollectError> {
    let chosen = parse_store_code(&store)?;
    store_window(&app, chosen)?.set_focus().map_err(window_failure)
}

fn ensure_on_store(window: &WebviewWindow, store: Store) -> Result<(), CollectError> {
    let page = window.url().map_err(|_| CollectError::WindowGone)?;
    if store_origin_matches(store, &page.origin().ascii_serialization()) {
        Ok(())
    } else {
        Err(CollectError::NotOnStore)
    }
}

async fn ask_page(window: &WebviewWindow, script: &str) -> Result<String, CollectError> {
    let (sender, mut receiver) = tokio::sync::mpsc::unbounded_channel();
    window
        .eval_with_callback(script, move |raw| {
            let _delivered = sender.send(raw);
        })
        .map_err(|_| CollectError::WindowGone)?;
    match tokio::time::timeout(PAGE_REPLY_LIMIT, receiver.recv()).await {
        Ok(Some(raw)) => Ok(raw),
        Ok(None) => Err(CollectError::WindowGone),
        Err(_) => Ok(String::new()),
    }
}

async fn wait_for_library(window: &WebviewWindow, store: Store) -> Result<(), CollectError> {
    let mut wait = LibraryWait::new(store);
    loop {
        match wait.observe(read_page_state(store, &ask_page(window, PAGE_STATE_SCRIPT).await?)) {
            Step::Proceed(()) => return Ok(()),
            Step::KeepWaiting => tokio::time::sleep(POLL_INTERVAL).await,
            Step::Stop(reason) => {
                let _shown = window.set_focus();
                return Err(reason);
            }
        }
    }
}

#[tauri::command]
async fn collect_from_store(app: AppHandle, store: String) -> Result<String, CollectError> {
    let chosen = parse_store_code(&store)?;
    let window = store_window(&app, chosen)?;
    wait_for_library(&window, chosen).await?;
    ensure_on_store(&window, chosen)?;
    window
        .eval(store_collector(chosen))
        .map_err(|_| CollectError::WindowGone)?;
    let mut wait = CollectWait::default();
    loop {
        tokio::time::sleep(POLL_INTERVAL).await;
        ensure_on_store(&window, chosen)?;
        match wait.observe(read_probe(&ask_page(&window, PROBE_SCRIPT).await?)) {
            Step::Proceed(payload) => return Ok(payload),
            Step::KeepWaiting => {}
            Step::Stop(reason) => return Err(reason),
        }
    }
}

fn main() {
    let started = tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            open_store_page,
            open_store_window,
            collect_from_store
        ])
        .run(tauri::generate_context!());
    if started.is_err() {
        std::process::exit(FAILED_TO_START);
    }
}
