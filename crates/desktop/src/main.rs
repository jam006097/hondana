#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::time::Duration;

use hondana_adapters::desktop::{
    CollectError, CollectWait, KINDLE_READER_WINDOW, KOBO_READER_WINDOW, LibraryWait, PAGE_STATE_SCRIPT, PROBE_SCRIPT,
    READER_POLL, ReaderWait, Step, UpdateError, kindle_reader_link, kobo_reader_program, library_page_url, page_reply,
    parse_store_code, read_page_state, read_probe, store_collector, store_origin_matches, store_window_label,
    updater_pubkey,
};
use hondana_adapters::presenter::StoreWindow;
use hondana_domain::{Store, official_store_link};
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder, Window, WindowEvent};
use tauri_plugin_updater::{Update, UpdaterExt};

const POLL_INTERVAL: Duration = Duration::from_millis(500);
const PAGE_REPLY_LIMIT: Duration = Duration::from_secs(5);
const LOGIN_WINDOW_SIZE: (f64, f64) = (1000.0, 800.0);
const FAILED_TO_START: i32 = 1;
const UPDATER_PUBKEY: &str = include_str!("../updater.pub");
const MAIN_WINDOW: &str = "main";

fn window_failure(error: impl std::fmt::Display) -> CollectError {
    CollectError::Window(error.to_string())
}

#[tauri::command]
fn open_store_page(url: &str) -> Result<(), CollectError> {
    let link = official_store_link(url).ok_or(CollectError::NotAStorePage)?;
    tauri_plugin_opener::open_url(link.as_str(), None::<&str>).map_err(window_failure)
}

fn bring_forward(window: &WebviewWindow) -> Result<(), CollectError> {
    window.show().map_err(window_failure)?;
    window.set_focus().map_err(window_failure)
}

fn page_window(app: &AppHandle, label: &str, title: &str, start: &str) -> Result<WebviewWindow, CollectError> {
    if let Some(window) = app.get_webview_window(label) {
        return Ok(window);
    }
    let start = start.parse().map_err(window_failure)?;
    let (width, height) = LOGIN_WINDOW_SIZE;
    WebviewWindowBuilder::new(app, label, WebviewUrl::External(start))
        .title(title)
        .inner_size(width, height)
        .visible(false)
        .build()
        .map_err(window_failure)
}

fn store_window(app: &AppHandle, store: Store) -> Result<WebviewWindow, CollectError> {
    page_window(
        app,
        store_window_label(store),
        &StoreWindow::title(store),
        library_page_url(store),
    )
}

#[tauri::command]
async fn open_store_window(app: AppHandle, store: String) -> Result<(), CollectError> {
    let chosen = parse_store_code(&store)?;
    bring_forward(&store_window(&app, chosen)?)
}

#[tauri::command]
async fn open_kindle_book(app: AppHandle, url: String) -> Result<(), CollectError> {
    let link = kindle_reader_link(&url)?;
    let window = page_window(
        &app,
        KINDLE_READER_WINDOW,
        StoreWindow::KINDLE_READER_TITLE,
        link.as_str(),
    )?;
    if window.url().map_err(|_| CollectError::WindowGone)?.as_str() != link.as_str() {
        window
            .navigate(link.as_str().parse().map_err(window_failure)?)
            .map_err(window_failure)?;
    }
    bring_forward(&window)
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
    let reply = tokio::time::timeout(PAGE_REPLY_LIMIT, receiver.recv()).await;
    page_reply(reply.unwrap_or_default(), window.url().is_ok())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WhenStuck {
    ShowTheWindow,
    StayQuiet,
}

async fn wait_for_library(window: &WebviewWindow, store: Store, stuck: WhenStuck) -> Result<(), CollectError> {
    let mut wait = LibraryWait::new(store);
    loop {
        match wait.observe(read_page_state(store, &ask_page(window, PAGE_STATE_SCRIPT).await?)) {
            Step::Proceed(()) => return Ok(()),
            Step::KeepWaiting => tokio::time::sleep(POLL_INTERVAL).await,
            Step::Stop(reason) => {
                if stuck == WhenStuck::ShowTheWindow {
                    let _shown = bring_forward(window);
                }
                return Err(reason);
            }
        }
    }
}

#[tauri::command]
async fn collect_from_store(app: AppHandle, store: String) -> Result<String, CollectError> {
    read_store(&app, &store, WhenStuck::ShowTheWindow).await
}

#[tauri::command]
async fn peek_store(app: AppHandle, store: String) -> Result<String, CollectError> {
    read_store(&app, &store, WhenStuck::StayQuiet).await
}

async fn read_store(app: &AppHandle, store: &str, stuck: WhenStuck) -> Result<String, CollectError> {
    let chosen = parse_store_code(store)?;
    let window = store_window(app, chosen)?;
    wait_for_library(&window, chosen, stuck).await?;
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

fn back_to_kobo_library(window: &WebviewWindow) -> Result<(), CollectError> {
    let library = library_page_url(Store::Kobo).parse().map_err(window_failure)?;
    window.navigate(library).map_err(window_failure)
}

fn reader_window(app: &AppHandle) -> Result<WebviewWindow, CollectError> {
    let window = page_window(
        app,
        KOBO_READER_WINDOW,
        StoreWindow::READER_TITLE,
        library_page_url(Store::Kobo),
    )?;
    if ensure_on_store(&window, Store::Kobo).is_err() {
        window.hide().map_err(window_failure)?;
        back_to_kobo_library(&window)?;
    }
    Ok(window)
}

#[tauri::command]
async fn prepare_kobo_reader(app: AppHandle) -> Result<(), CollectError> {
    reader_window(&app).map(|_| ())
}

#[tauri::command]
async fn open_kobo_book(app: AppHandle, id: String) -> Result<(), CollectError> {
    let program = kobo_reader_program(&id)?;
    let window = reader_window(&app)?;
    wait_for_library(&window, Store::Kobo, WhenStuck::ShowTheWindow)
        .await
        .map_err(CollectError::while_opening_a_book)?;
    ensure_on_store(&window, Store::Kobo)?;
    window.eval(program).map_err(|_| CollectError::WindowGone)?;
    let mut wait = ReaderWait::default();
    loop {
        tokio::time::sleep(READER_POLL).await;
        let page = read_page_state(Store::Kobo, &ask_page(&window, PAGE_STATE_SCRIPT).await?);
        let probe = read_probe(&ask_page(&window, PROBE_SCRIPT).await?);
        match wait.observe(page, probe) {
            Step::Proceed(()) => return bring_forward(&window),
            Step::KeepWaiting => {}
            Step::Stop(reason) => return Err(reason),
        }
    }
}

async fn find_update(app: &AppHandle) -> Result<Option<Update>, UpdateError> {
    if updater_pubkey(UPDATER_PUBKEY).is_none() {
        return Ok(None);
    }
    let updater = app.updater().map_err(|_| UpdateError::CheckFailed)?;
    updater.check().await.map_err(|_| UpdateError::CheckFailed)
}

#[tauri::command]
async fn check_for_update(app: AppHandle) -> Result<Option<String>, UpdateError> {
    Ok(find_update(&app).await?.map(|update| update.version))
}

#[tauri::command]
async fn install_update(app: AppHandle) -> Result<(), UpdateError> {
    let update = find_update(&app).await?.ok_or(UpdateError::NoUpdate)?;
    update
        .download_and_install(|_, _| {}, || {})
        .await
        .map_err(|_| UpdateError::InstallFailed)?;
    app.restart()
}

fn keep_reader_ready(window: &Window, event: &WindowEvent) {
    let label = window.label();
    if let WindowEvent::CloseRequested { api, .. } = event
        && label == KOBO_READER_WINDOW
    {
        api.prevent_close();
        let _hidden = window.hide();
        if let Some(reader) = window.app_handle().get_webview_window(KOBO_READER_WINDOW) {
            let _back = back_to_kobo_library(&reader);
        }
    }
    if matches!(event, WindowEvent::Destroyed) && label == MAIN_WINDOW {
        window.app_handle().exit(0);
    }
}

fn main() {
    let updater = tauri_plugin_updater::Builder::new().pubkey(updater_pubkey(UPDATER_PUBKEY).unwrap_or_default());
    let started = tauri::Builder::default()
        .plugin(updater.build())
        .on_window_event(keep_reader_ready)
        .invoke_handler(tauri::generate_handler![
            open_store_page,
            open_store_window,
            collect_from_store,
            peek_store,
            open_kindle_book,
            prepare_kobo_reader,
            open_kobo_book,
            check_for_update,
            install_update
        ])
        .run(tauri::generate_context!());
    if started.is_err() {
        std::process::exit(FAILED_TO_START);
    }
}
