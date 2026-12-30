#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::time::Duration;

use hondana_adapters::desktop::{
    PROBE_SCRIPT, Probe, library_page_url, read_probe, store_collector, store_window_label,
};
use hondana_adapters::presenter::{StoreWindow, store_from_value};
use hondana_adapters::store_for_origin;
use hondana_domain::{Store, official_store_link};
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

const NOT_A_STORE_PAGE: &str = "ストアの公式ページ以外は開きません";
const UNKNOWN_STORE: &str = "対応していないストアです";
const OPEN_LOGIN_FIRST: &str = "先にログインの窓を開いてください";
const NOT_ON_STORE: &str =
    "ログインの窓がストアのページを表示していません。ログインして本棚を開いてから読み込んでください";
const WINDOW_GONE: &str = "ログインの窓が閉じられました";
const TOO_SLOW: &str = "本棚の読み込みが時間内に終わりませんでした。もう一度押してください";
const PROBE_INTERVAL: Duration = Duration::from_millis(500);
const PROBE_REPLY_LIMIT: Duration = Duration::from_secs(5);
const MAX_PROBES: u32 = 600;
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

#[tauri::command]
async fn open_store_window(app: AppHandle, store: String) -> Result<(), String> {
    let store = parse_store(&store)?;
    if let Some(window) = app.get_webview_window(store_window_label(store)) {
        return window.set_focus().map_err(show_error);
    }
    let start = library_page_url(store).parse().map_err(show_error)?;
    let (width, height) = LOGIN_WINDOW_SIZE;
    WebviewWindowBuilder::new(&app, store_window_label(store), WebviewUrl::External(start))
        .title(StoreWindow::title(store))
        .inner_size(width, height)
        .incognito(true)
        .build()
        .map(|_| ())
        .map_err(show_error)
}

fn ensure_on_store(window: &WebviewWindow, store: Store) -> Result<(), String> {
    let page = window.url().map_err(|_| WINDOW_GONE.to_owned())?;
    if store_for_origin(&page.origin().ascii_serialization()) == Some(store) {
        Ok(())
    } else {
        Err(NOT_ON_STORE.to_owned())
    }
}

async fn probe(window: &WebviewWindow) -> Result<Probe, String> {
    let (sender, mut receiver) = tokio::sync::mpsc::unbounded_channel();
    window
        .eval_with_callback(PROBE_SCRIPT, move |raw| {
            let _delivered = sender.send(raw);
        })
        .map_err(|_| WINDOW_GONE.to_owned())?;
    match tokio::time::timeout(PROBE_REPLY_LIMIT, receiver.recv()).await {
        Ok(Some(raw)) => Ok(read_probe(&raw)),
        Ok(None) => Err(WINDOW_GONE.to_owned()),
        Err(_) => Ok(Probe::Waiting),
    }
}

#[tauri::command]
async fn collect_from_store(app: AppHandle, store: String) -> Result<String, String> {
    let store = parse_store(&store)?;
    let window = app
        .get_webview_window(store_window_label(store))
        .ok_or_else(|| OPEN_LOGIN_FIRST.to_owned())?;
    ensure_on_store(&window, store)?;
    window
        .eval(store_collector(store))
        .map_err(|_| WINDOW_GONE.to_owned())?;
    for _ in 0..MAX_PROBES {
        tokio::time::sleep(PROBE_INTERVAL).await;
        ensure_on_store(&window, store)?;
        match probe(&window).await? {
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
