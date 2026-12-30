#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::time::Duration;

use hondana_adapters::desktop::{
    PAGE_STATE_SCRIPT, PROBE_SCRIPT, PageState, Probe, library_page_url, read_page_state, read_probe, store_collector,
    store_window_label,
};
use hondana_adapters::presenter::{StoreWindow, store_from_value};
use hondana_adapters::store_for_origin;
use hondana_domain::{Store, official_store_link};
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

const NOT_A_STORE_PAGE: &str = "ストアの公式ページ以外は開きません";
const UNKNOWN_STORE: &str = "対応していないストアです";
const NOT_ON_STORE: &str =
    "ログインの窓がストアのページを表示していません。ログインして本棚を開いてから読み込んでください";
const WINDOW_GONE: &str = "ログインの窓が閉じられました";
const PAGE_TOO_SLOW: &str = "ストアのページが時間内に開きませんでした。もう一度押してください";
const TOO_SLOW: &str = "本棚の読み込みが時間内に終わりませんでした。もう一度押してください";
const PROBE_INTERVAL: Duration = Duration::from_millis(500);
const PROBE_REPLY_LIMIT: Duration = Duration::from_secs(5);
const MAX_PROBES: u32 = 600;
const MAX_PAGE_CHECKS: u32 = 40;
const CHECKS_BEFORE_ASKING_TO_LOG_IN: u32 = 10;
const LOGIN_WINDOW_SIZE: (f64, f64) = (1000.0, 800.0);
const FAILED_TO_START: i32 = 1;

fn parse_store(code: &str) -> Result<Store, String> {
    store_from_value(code).ok_or_else(|| UNKNOWN_STORE.to_owned())
}

fn show_error(error: impl std::fmt::Display) -> String {
    error.to_string()
}

#[tauri::command]
fn open_store_page(url: &str) -> Result<(), String> {
    let link = official_store_link(url).ok_or_else(|| NOT_A_STORE_PAGE.to_owned())?;
    tauri_plugin_opener::open_url(link.as_str(), None::<&str>).map_err(show_error)
}

fn store_window(app: &AppHandle, store: Store) -> Result<WebviewWindow, String> {
    if let Some(window) = app.get_webview_window(store_window_label(store)) {
        return Ok(window);
    }
    let start = library_page_url(store).parse().map_err(show_error)?;
    let (width, height) = LOGIN_WINDOW_SIZE;
    WebviewWindowBuilder::new(app, store_window_label(store), WebviewUrl::External(start))
        .title(StoreWindow::title(store))
        .inner_size(width, height)
        .build()
        .map_err(show_error)
}

#[tauri::command]
async fn open_store_window(app: AppHandle, store: String) -> Result<(), String> {
    let store = parse_store(&store)?;
    store_window(&app, store)?.set_focus().map_err(show_error)
}

fn ensure_on_store(window: &WebviewWindow, store: Store) -> Result<(), String> {
    let page = window.url().map_err(|_| WINDOW_GONE.to_owned())?;
    if store_for_origin(&page.origin().ascii_serialization()) == Some(store) {
        Ok(())
    } else {
        Err(NOT_ON_STORE.to_owned())
    }
}

async fn ask_page(window: &WebviewWindow, script: &str) -> Result<String, String> {
    let (sender, mut receiver) = tokio::sync::mpsc::unbounded_channel();
    window
        .eval_with_callback(script, move |raw| {
            let _delivered = sender.send(raw);
        })
        .map_err(|_| WINDOW_GONE.to_owned())?;
    match tokio::time::timeout(PROBE_REPLY_LIMIT, receiver.recv()).await {
        Ok(Some(raw)) => Ok(raw),
        Ok(None) => Err(WINDOW_GONE.to_owned()),
        Err(_) => Ok(String::new()),
    }
}

async fn wait_for_library(window: &WebviewWindow, store: Store) -> Result<(), String> {
    let mut checks_elsewhere = 0;
    for _ in 0..MAX_PAGE_CHECKS {
        match read_page_state(store, &ask_page(window, PAGE_STATE_SCRIPT).await?) {
            PageState::Ready => return Ok(()),
            PageState::Loading => checks_elsewhere = 0,
            PageState::Elsewhere => checks_elsewhere += 1,
        }
        if checks_elsewhere >= CHECKS_BEFORE_ASKING_TO_LOG_IN {
            let _shown = window.set_focus();
            return Err(StoreWindow::login_needed_notice(store));
        }
        tokio::time::sleep(PROBE_INTERVAL).await;
    }
    Err(PAGE_TOO_SLOW.to_owned())
}

#[tauri::command]
async fn collect_from_store(app: AppHandle, store: String) -> Result<String, String> {
    let store = parse_store(&store)?;
    let window = store_window(&app, store)?;
    wait_for_library(&window, store).await?;
    ensure_on_store(&window, store)?;
    window
        .eval(store_collector(store))
        .map_err(|_| WINDOW_GONE.to_owned())?;
    for _ in 0..MAX_PROBES {
        tokio::time::sleep(PROBE_INTERVAL).await;
        ensure_on_store(&window, store)?;
        match read_probe(&ask_page(&window, PROBE_SCRIPT).await?) {
            Probe::Done(payload) => return Ok(payload),
            Probe::Failed(message) => return Err(message),
            Probe::Waiting => {}
        }
    }
    Err(TOO_SLOW.to_owned())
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
