use std::time::Duration;

use hondana_adapters::desktop::{
    CollectError, LOGIN_EVENT, LoginNews, LoginReport, PageWatch,
    store_of_window,
};
use hondana_domain::Store;
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};

use crate::MAIN_WINDOW;

const LOOK_EVERY: Duration = Duration::from_secs(1);

fn tell(app: &AppHandle, report: LoginReport) {
    let _told = app.emit_to(MAIN_WINDOW, LOGIN_EVENT, report.to_payload());
}

pub fn tell_outcome<T>(
    window: &WebviewWindow,
    store: Store,
    reply: &Result<T, CollectError>,
) {
    let news = LoginNews::ListRead;
    let report = match (reply, window.url()) {
        (Ok(_), _) => LoginReport { store, news },
        (Err(CollectError::LoginNeeded(_)), Ok(page)) => {
            LoginReport::refused_on(store, page.as_str())
        }
        (Err(_), _) => return,
    };
    tell(window.app_handle(), report);
}

pub fn follow(window: &WebviewWindow) {
    if let Some(store) = store_of_window(window.label()) {
        tauri::async_runtime::spawn(watch_pages(window.clone(), store));
    }
}

async fn watch_pages(window: WebviewWindow, store: Store) {
    let app = window.app_handle().clone();
    let label = window.label().to_owned();
    let mut watch = PageWatch::new(store);
    while app.get_webview_window(&label).is_some() {
        let page = window.url().ok();
        let url = page.as_ref().map_or("", |page| page.as_str());
        if let Some(report) = watch.observe(url) {
            tell(&app, report);
        }
        tokio::time::sleep(LOOK_EVERY).await;
    }
    if let Some(report) = watch.last_word() {
        tell(&app, report);
    }
}
