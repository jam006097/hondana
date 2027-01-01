use hondana_adapters::desktop::{
    CollectError, CollectWait, POLL_INTERVAL, Step, parse_store_code,
    store_collector,
};
use hondana_domain::Store;
use tauri::{AppHandle, WebviewWindow};

use crate::login;
use crate::store_pages::{
    offer_login, probe_page, store_window, wait_for_library,
};
use crate::windows::{ensure_on_store, run_on_store};

#[tauri::command]
pub async fn collect_from_store(
    app: AppHandle,
    store: String,
) -> Result<String, CollectError> {
    read_store(&app, &store).await
}

async fn read_store(
    app: &AppHandle,
    store: &str,
) -> Result<String, CollectError> {
    let chosen = parse_store_code(store)?;
    let window = store_window(app, chosen)?;
    wait_for_library(&window, chosen).await?;
    let reply = collect_on_page(&window, chosen).await;
    login::tell_outcome(&window, chosen, &reply);
    reply.map_err(|reason| offer_login(&window, chosen, reason))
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
