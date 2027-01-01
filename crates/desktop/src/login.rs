use std::time::Duration;

use hondana_adapters::desktop::{
    CollectError, LOGIN_EVENT, LoginNews, LoginReport, PageWatch,
    library_page_url, store_code, store_of_window,
};
use hondana_domain::Store;
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};

use crate::windows::{MAIN_WINDOW, is_open, page_window};

const LOOK_EVERY: Duration = Duration::from_secs(1);
const LOOKS_AT_MOST: u32 = 20;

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

fn address(window: &WebviewWindow) -> String {
    window.url().map_or_default(String::from)
}

pub fn looking_window_label(store: Store) -> String {
    format!("looking-{}", store_code(store))
}

async fn look_again(app: &AppHandle, store: Store) {
    let label = looking_window_label(store);
    let library = library_page_url(store);
    let Ok(window) = page_window(app, &label, &label, library, |_| {}) else {
        return;
    };
    let mut watch = PageWatch::new(store);
    for _ in 0..LOOKS_AT_MOST {
        if let Some(report) = watch.observe(&address(&window)) {
            tell(app, report);
            if report.news.is_final() {
                break;
            }
        }
        tokio::time::sleep(LOOK_EVERY).await;
    }
    let _closed = window.destroy();
}

async fn watch_pages(window: WebviewWindow, store: Store) {
    let app = window.app_handle().clone();
    let mut watch = PageWatch::new(store);
    while is_open(&window) {
        if let Some(report) = watch.observe(&address(&window)) {
            tell(&app, report);
        }
        tokio::time::sleep(LOOK_EVERY).await;
    }
    match watch.last_word() {
        Some(report) if report.news == LoginNews::LibraryShown => {
            look_again(&app, store).await;
        }
        Some(report) => tell(&app, report),
        None => {}
    }
}
