use hondana_adapters::desktop::{
    CollectError, KindleOpening, PAGE_STATE_SCRIPT, READER_POLL, ReaderErrand,
    ReaderWait, ReaderWindowMove, Step, kindle_reader_link, library_page_url,
    parse_store_code, read_page_state, reader_program, reader_window_label,
    reader_window_move, waiting_reader_store,
};
use hondana_adapters::presenter::StoreWindow;
use hondana_domain::Store;
use tauri::{AppHandle, Manager, WebviewWindow, Window, WindowEvent};

use crate::login;
use crate::store_pages::{offer_login, probe_page, wait_for_library};
use crate::windows::{
    ask_page, back_to_library, bring_forward, ensure_on_store, is_open,
    page_window, run_on_store, window_failure,
};

#[tauri::command]
pub async fn open_kindle_book(
    app: AppHandle,
    url: String,
) -> Result<(), CollectError> {
    let link = kindle_reader_link(&url)?;
    let window = page_window(
        &app,
        reader_window_label(Store::Kindle),
        &StoreWindow::reader_title(Store::Kindle),
        link.as_str(),
        login::follow,
    )?;
    show_kindle_book(&window, link.as_str())?;
    let reply = watch_kindle_book(&window, link.as_str()).await;
    if reply.is_err() {
        login::tell_outcome(&window, Store::Kindle, &reply);
    }
    reply
}

fn show_kindle_book(
    window: &WebviewWindow,
    link: &str,
) -> Result<(), CollectError> {
    let shown = window.url().ok();
    if shown.as_ref().map(tauri::Url::as_str) != Some(link) {
        window
            .navigate(link.parse().map_err(window_failure)?)
            .map_err(window_failure)?;
    }
    bring_forward(window)
}

async fn watch_kindle_book(
    window: &WebviewWindow,
    link: &str,
) -> Result<(), CollectError> {
    let mut opening = KindleOpening::new(link);
    loop {
        tokio::time::sleep(READER_POLL).await;
        if !is_open(window) {
            return Err(CollectError::WINDOW_GONE);
        }
        let page = window.url().map_or_default(String::from);
        match opening.observe(&page) {
            Step::Proceed(()) => return Ok(()),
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
        login::follow,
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
pub async fn prepare_reader(
    app: AppHandle,
    store: String,
) -> Result<(), CollectError> {
    reader_window(&app, parse_store_code(&store)?, ReaderErrand::WarmUp)
        .map(|_| ())
}

#[tauri::command]
pub async fn open_in_reader(
    app: AppHandle,
    store: String,
    id: String,
) -> Result<(), CollectError> {
    let chosen = parse_store_code(&store)?;
    let program = reader_program(chosen, &id)?;
    let window = reader_window(&app, chosen, ReaderErrand::OpenABook)?;
    wait_for_library(&window, chosen)
        .await
        .map_err(CollectError::while_opening_a_book)?;
    let reply = turn_to_the_book(&window, chosen, &program).await;
    login::tell_outcome(&window, chosen, &reply);
    reply.map_err(|reason| {
        offer_login(&window, chosen, reason).while_opening_a_book()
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

pub fn keep_reader_ready(window: &Window, event: &WindowEvent) {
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
}
