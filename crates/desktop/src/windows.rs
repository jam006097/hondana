use std::time::Duration;

use hondana_adapters::desktop::{
    CollectError, library_page_url, never_opened, page_reply, store_page_shown,
};
use hondana_domain::Store;
use tauri::{
    AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder,
};

use crate::checking::{UNREACHABLE_CHECK, checking, starts_signed_out};

pub const MAIN_WINDOW: &str = "main";
const UNREACHABLE: &str = "https://127.0.0.1:9/";
const PAGE_REPLY_LIMIT: Duration = Duration::from_secs(5);
const LOGIN_WINDOW_SIZE: (f64, f64) = (1000.0, 800.0);

pub fn window_failure(error: impl std::fmt::Display) -> CollectError {
    CollectError::Window(error.to_string())
}

pub fn bring_forward(window: &WebviewWindow) -> Result<(), CollectError> {
    window.unminimize().map_err(window_failure)?;
    window.show().map_err(window_failure)?;
    window.set_focus().map_err(window_failure)
}

fn first_page(start: tauri::Url) -> tauri::Url {
    if checking(UNREACHABLE_CHECK) {
        UNREACHABLE.parse().unwrap_or(start)
    } else {
        start
    }
}

fn with_a_page(
    window: WebviewWindow,
    start: tauri::Url,
) -> Result<WebviewWindow, CollectError> {
    let page = window.url().ok();
    if never_opened(page.as_ref().map(tauri::Url::as_str)) {
        window.navigate(start).map_err(window_failure)?;
    }
    Ok(window)
}

pub fn page_window(
    app: &AppHandle,
    label: &str,
    title: &str,
    start: &str,
    on_open: fn(&WebviewWindow),
) -> Result<WebviewWindow, CollectError> {
    let start = start.parse().map_err(window_failure)?;
    if let Some(window) = app.get_webview_window(label) {
        return with_a_page(window, start);
    }
    let (width, height) = LOGIN_WINDOW_SIZE;
    let built = WebviewWindowBuilder::new(
        app,
        label,
        WebviewUrl::External(first_page(start)),
    )
    .title(title)
    .inner_size(width, height)
    .visible(false)
    .incognito(starts_signed_out())
    .build();
    built.inspect(on_open).or_else(|error| {
        app.get_webview_window(label)
            .ok_or_else(|| window_failure(error))
    })
}

pub fn is_open(window: &WebviewWindow) -> bool {
    window.is_visible().is_ok()
}

pub fn ensure_on_store(
    window: &WebviewWindow,
    store: Store,
) -> Result<(), CollectError> {
    let origin = window.url().ok().map(|page| page.origin());
    let origin = origin.map(|origin| origin.ascii_serialization());
    store_page_shown(store, origin.as_deref(), is_open(window))
}

pub async fn ask_page(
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
    page_reply(reply.unwrap_or_default(), is_open(window))
}

pub fn back_to_library(
    window: &WebviewWindow,
    store: Store,
) -> Result<(), CollectError> {
    let library = library_page_url(store).parse().map_err(window_failure)?;
    window.navigate(library).map_err(window_failure)
}

pub fn run_on_store(
    window: &WebviewWindow,
    store: Store,
    program: &str,
) -> Result<(), CollectError> {
    ensure_on_store(window, store)?;
    window.eval(program).map_err(|_| CollectError::WINDOW_GONE)
}
