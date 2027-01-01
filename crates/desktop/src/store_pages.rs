use hondana_adapters::desktop::{
    CollectError, LibraryWait, PAGE_STATE_SCRIPT, POLL_INTERVAL, PROBE_SCRIPT,
    Probe, Step, library_page_url, parse_store_code, read_page_state,
    read_probe, store_window_label,
};
use hondana_adapters::presenter::StoreWindow;
use hondana_domain::{Store, official_store_link};
use tauri::{AppHandle, WebviewWindow};

use crate::login;
use crate::windows::{
    ask_page, back_to_library, bring_forward, page_window, window_failure,
};

pub fn store_window(
    app: &AppHandle,
    store: Store,
) -> Result<WebviewWindow, CollectError> {
    page_window(
        app,
        store_window_label(store),
        &StoreWindow::title(store),
        library_page_url(store),
        login::follow,
    )
}

#[tauri::command]
pub fn open_store_page(url: &str) -> Result<(), CollectError> {
    let link =
        official_store_link(url).ok_or(CollectError::NOT_A_STORE_PAGE)?;
    tauri_plugin_opener::open_url(link.as_str(), None::<&str>)
        .map_err(window_failure)
}

#[tauri::command]
pub async fn open_store_window(
    app: AppHandle,
    store: String,
) -> Result<(), CollectError> {
    let chosen = parse_store_code(&store)?;
    bring_forward(&store_window(&app, chosen)?)
}

#[tauri::command]
pub async fn check_login(
    app: AppHandle,
    store: String,
) -> Result<(), CollectError> {
    store_window(&app, parse_store_code(&store)?).map(|_| ())
}

pub async fn wait_for_library(
    window: &WebviewWindow,
    store: Store,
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
                let _shown = bring_forward(window);
                let outcome = Err(reason);
                login::tell_outcome(window, store, &outcome);
                return outcome;
            }
        }
    }
}

pub fn offer_login(
    window: &WebviewWindow,
    store: Store,
    reason: CollectError,
) -> CollectError {
    if reason == CollectError::LoginNeeded(store) {
        let _back = back_to_library(window, store);
        let _shown = bring_forward(window);
    }
    reason
}

pub async fn probe_page(window: &WebviewWindow) -> Result<Probe, CollectError> {
    Ok(read_probe(&ask_page(window, PROBE_SCRIPT).await?))
}
