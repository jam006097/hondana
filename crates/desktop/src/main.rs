#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(debug_assertions)]
mod live_check;
#[cfg(debug_assertions)]
use live_check::start_if_asked as check_live_if_asked;

use std::time::Duration;

use hondana_adapters::desktop::{
    CollectError, CollectWait, LibraryWait, PAGE_STATE_SCRIPT, PROBE_SCRIPT,
    Probe, READER_POLL, ReaderErrand, ReaderWait, ReaderWindowMove, Step,
    UpdateError, kindle_reader_link, library_page_url, page_reply,
    parse_store_code, read_page_state, read_probe, reader_program,
    reader_window_label, reader_window_move, store_collector,
    store_origin_matches, store_window_label, updater_pubkey,
    waiting_reader_store,
};
use hondana_adapters::presenter::StoreWindow;
use hondana_domain::{Store, official_store_link};
use tauri::{
    AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder,
    Window, WindowEvent,
};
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
    let link =
        official_store_link(url).ok_or(CollectError::NOT_A_STORE_PAGE)?;
    tauri_plugin_opener::open_url(link.as_str(), None::<&str>)
        .map_err(window_failure)
}

fn bring_forward(window: &WebviewWindow) -> Result<(), CollectError> {
    window.show().map_err(window_failure)?;
    window.set_focus().map_err(window_failure)
}

fn page_window(
    app: &AppHandle,
    label: &str,
    title: &str,
    start: &str,
) -> Result<WebviewWindow, CollectError> {
    if let Some(window) = app.get_webview_window(label) {
        return Ok(window);
    }
    let start = start.parse().map_err(window_failure)?;
    let (width, height) = LOGIN_WINDOW_SIZE;
    let built =
        WebviewWindowBuilder::new(app, label, WebviewUrl::External(start))
            .title(title)
            .inner_size(width, height)
            .visible(false)
            .build();
    built.or_else(|error| {
        app.get_webview_window(label)
            .ok_or_else(|| window_failure(error))
    })
}

fn store_window(
    app: &AppHandle,
    store: Store,
) -> Result<WebviewWindow, CollectError> {
    page_window(
        app,
        store_window_label(store),
        &StoreWindow::title(store),
        library_page_url(store),
    )
}

#[tauri::command]
async fn open_store_window(
    app: AppHandle,
    store: String,
) -> Result<(), CollectError> {
    let chosen = parse_store_code(&store)?;
    bring_forward(&store_window(&app, chosen)?)
}

#[tauri::command]
async fn open_kindle_book(
    app: AppHandle,
    url: String,
) -> Result<(), CollectError> {
    let link = kindle_reader_link(&url)?;
    let window = page_window(
        &app,
        reader_window_label(Store::Kindle),
        &StoreWindow::reader_title(Store::Kindle),
        link.as_str(),
    )?;
    if window
        .url()
        .map_err(|_| CollectError::WINDOW_GONE)?
        .as_str()
        != link.as_str()
    {
        window
            .navigate(link.as_str().parse().map_err(window_failure)?)
            .map_err(window_failure)?;
    }
    bring_forward(&window)
}

fn ensure_on_store(
    window: &WebviewWindow,
    store: Store,
) -> Result<(), CollectError> {
    let page = window.url().map_err(|_| CollectError::WINDOW_GONE)?;
    if store_origin_matches(store, &page.origin().ascii_serialization()) {
        Ok(())
    } else {
        Err(CollectError::NOT_ON_STORE)
    }
}

async fn ask_page(
    window: &WebviewWindow,
    script: &str,
) -> Result<String, CollectError> {
    let (sender, mut receiver) = tokio::sync::mpsc::unbounded_channel();
    window
        .eval_with_callback(script, move |raw| {
            let _delivered = sender.send(raw);
        })
        .map_err(|_| CollectError::WINDOW_GONE)?;
    let reply = tokio::time::timeout(PAGE_REPLY_LIMIT, receiver.recv()).await;
    page_reply(reply.unwrap_or_default(), window.url().is_ok())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WhenStuck {
    ShowTheWindow,
    StayQuiet,
}

async fn wait_for_library(
    window: &WebviewWindow,
    store: Store,
    stuck: WhenStuck,
) -> Result<(), CollectError> {
    let mut wait = LibraryWait::new(store);
    loop {
        match wait.observe(read_page_state(
            store,
            &ask_page(window, PAGE_STATE_SCRIPT).await?,
        )) {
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
async fn collect_from_store(
    app: AppHandle,
    store: String,
) -> Result<String, CollectError> {
    read_store(&app, &store, WhenStuck::ShowTheWindow).await
}

#[tauri::command]
async fn peek_store(
    app: AppHandle,
    store: String,
) -> Result<String, CollectError> {
    read_store(&app, &store, WhenStuck::StayQuiet).await
}

fn back_to_library(
    window: &WebviewWindow,
    store: Store,
) -> Result<(), CollectError> {
    let library = library_page_url(store).parse().map_err(window_failure)?;
    window.navigate(library).map_err(window_failure)
}

fn offer_login(
    window: &WebviewWindow,
    store: Store,
    reason: CollectError,
    stuck: WhenStuck,
) -> CollectError {
    if reason == CollectError::LoginNeeded(store)
        && stuck == WhenStuck::ShowTheWindow
    {
        let _back = back_to_library(window, store);
        let _shown = bring_forward(window);
    }
    reason
}

async fn read_store(
    app: &AppHandle,
    store: &str,
    stuck: WhenStuck,
) -> Result<String, CollectError> {
    let chosen = parse_store_code(store)?;
    let window = store_window(app, chosen)?;
    wait_for_library(&window, chosen, stuck).await?;
    collect_on_page(&window, chosen)
        .await
        .map_err(|reason| offer_login(&window, chosen, reason, stuck))
}

fn run_on_store(
    window: &WebviewWindow,
    store: Store,
    program: &str,
) -> Result<(), CollectError> {
    ensure_on_store(window, store)?;
    window.eval(program).map_err(|_| CollectError::WINDOW_GONE)
}

async fn probe_page(window: &WebviewWindow) -> Result<Probe, CollectError> {
    Ok(read_probe(&ask_page(window, PROBE_SCRIPT).await?))
}

async fn collect_on_page(
    window: &WebviewWindow,
    chosen: Store,
) -> Result<String, CollectError> {
    run_on_store(window, chosen, store_collector(chosen))?;
    let mut wait = CollectWait::new(chosen);
    loop {
        tokio::time::sleep(POLL_INTERVAL).await;
        ensure_on_store(window, chosen)?;
        match wait.observe(probe_page(window).await?) {
            Step::Proceed(payload) => return Ok(payload),
            Step::KeepWaiting => {}
            Step::Stop(reason) => return Err(reason),
        }
    }
}

fn reader_window(
    app: &AppHandle,
    store: Store,
    errand: ReaderErrand,
) -> Result<WebviewWindow, CollectError> {
    let window = page_window(
        app,
        reader_window_label(store),
        &StoreWindow::reader_title(store),
        library_page_url(store),
    )?;
    let at_library = ensure_on_store(&window, store).is_ok();
    if reader_window_move(errand, at_library)
        == ReaderWindowMove::ReturnToLibrary
    {
        window.hide().map_err(window_failure)?;
        back_to_library(&window, store)?;
    }
    Ok(window)
}

#[tauri::command]
async fn prepare_reader(
    app: AppHandle,
    store: String,
) -> Result<(), CollectError> {
    reader_window(&app, parse_store_code(&store)?, ReaderErrand::WarmUp)
        .map(|_| ())
}

#[tauri::command]
async fn open_in_reader(
    app: AppHandle,
    store: String,
    id: String,
) -> Result<(), CollectError> {
    let chosen = parse_store_code(&store)?;
    let program = reader_program(chosen, &id)?;
    let window = reader_window(&app, chosen, ReaderErrand::OpenABook)?;
    wait_for_library(&window, chosen, WhenStuck::ShowTheWindow)
        .await
        .map_err(CollectError::while_opening_a_book)?;
    turn_to_the_book(&window, chosen, &program)
        .await
        .map_err(|reason| {
            offer_login(&window, chosen, reason, WhenStuck::ShowTheWindow)
                .while_opening_a_book()
        })
}

async fn turn_to_the_book(
    window: &WebviewWindow,
    store: Store,
    program: &str,
) -> Result<(), CollectError> {
    run_on_store(window, store, program)?;
    let mut wait = ReaderWait::new(store);
    loop {
        tokio::time::sleep(READER_POLL).await;
        let page =
            read_page_state(store, &ask_page(window, PAGE_STATE_SCRIPT).await?);
        let probe = probe_page(window).await?;
        match wait.observe(page, probe) {
            Step::Proceed(()) => return bring_forward(window),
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
async fn check_for_update(
    app: AppHandle,
) -> Result<Option<String>, UpdateError> {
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
        && let Some(store) = waiting_reader_store(label)
    {
        api.prevent_close();
        let _hidden = window.hide();
        if let Some(reader) = window.app_handle().get_webview_window(label) {
            let _back = back_to_library(&reader, store);
        }
    }
    if matches!(event, WindowEvent::Destroyed) && label == MAIN_WINDOW {
        window.app_handle().exit(0);
    }
}

#[cfg(not(debug_assertions))]
fn check_live_if_asked(_app: &AppHandle) {}

fn main() {
    let pubkey = updater_pubkey(UPDATER_PUBKEY).unwrap_or_default();
    let updater = tauri_plugin_updater::Builder::new().pubkey(pubkey);
    let started = tauri::Builder::default()
        .plugin(updater.build())
        .on_window_event(keep_reader_ready)
        .invoke_handler(tauri::generate_handler![
            open_store_page,
            open_store_window,
            collect_from_store,
            peek_store,
            open_kindle_book,
            prepare_reader,
            open_in_reader,
            check_for_update,
            install_update
        ])
        .setup(|app| {
            check_live_if_asked(app.handle());
            Ok(())
        })
        .run(tauri::generate_context!());
    if started.is_err() {
        std::process::exit(FAILED_TO_START);
    }
}
