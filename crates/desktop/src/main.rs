#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use hondana_adapters::desktop::scan_results_to_json;
use hondana_domain::official_store_link;
use hondana_local_sources::{mac_paths, scan};

const NOT_A_STORE_PAGE: &str = "ストアの公式ページ以外は開きません";
const FAILED_TO_START: i32 = 1;

#[tauri::command]
fn read_local_libraries() -> String {
    let home = std::env::home_dir().unwrap_or_default();
    scan_results_to_json(&scan(&mac_paths(&home)))
}

#[tauri::command]
fn open_store_page(url: &str) -> Result<(), String> {
    let link = official_store_link(url).ok_or_else(|| NOT_A_STORE_PAGE.to_owned())?;
    tauri_plugin_opener::open_url(link.as_str(), None::<&str>).map_err(|error| error.to_string())
}

fn main() {
    let started = tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![read_local_libraries, open_store_page])
        .run(tauri::generate_context!());
    if started.is_err() {
        std::process::exit(FAILED_TO_START);
    }
}
