#![deny(clippy::non_ascii_literal, non_ascii_idents)]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod book_opening;
mod checking;
#[cfg(debug_assertions)]
mod live_check;
mod login;
mod menu;
mod shelf_reading;
mod store_pages;
mod updates;
mod windows;
#[cfg(debug_assertions)]
use live_check::start_if_asked as check_live_if_asked;

use tauri::{Manager, Window, WindowEvent};

const FAILED_TO_START: i32 = 1;

fn follow_windows(window: &Window, event: &WindowEvent) {
    book_opening::keep_reader_ready(window, event);
    if matches!(event, WindowEvent::Destroyed)
        && window.label() == windows::MAIN_WINDOW
    {
        window.app_handle().exit(0);
    }
}

#[cfg(not(debug_assertions))]
fn check_live_if_asked(_app: &tauri::AppHandle) {}

fn main() {
    let started = tauri::Builder::default()
        .plugin(updates::updater())
        .on_window_event(follow_windows)
        .invoke_handler(tauri::generate_handler![
            store_pages::open_store_page,
            store_pages::open_store_window,
            shelf_reading::collect_from_store,
            book_opening::open_kindle_book,
            book_opening::prepare_reader,
            store_pages::check_login,
            book_opening::open_in_reader,
            updates::check_for_update,
            updates::install_update
        ])
        .setup(|app| {
            check_live_if_asked(app.handle());
            Ok(menu::install(app.handle())?)
        })
        .run(tauri::generate_context!());
    if started.is_err() {
        std::process::exit(FAILED_TO_START);
    }
}
