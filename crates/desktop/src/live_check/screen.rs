use std::time::Duration;

use hondana_adapters::desktop::store_code;
use hondana_domain::Store;
use tauri::{AppHandle, Manager, WebviewWindow};

use crate::{MAIN_WINDOW, POLL_INTERVAL, ask_page};

const SCREEN_LOOKS: u32 = 40;
const LONG_LOOKS: u32 = 400;
pub const NOTED: &str = "window.noted";
const TOAST: &str = ".toast:not(.opening)";

pub fn main_window(app: &AppHandle) -> Result<WebviewWindow, String> {
    app.get_webview_window(MAIN_WINDOW)
        .ok_or_else(|| String::from("the main window is gone"))
}

pub fn eval(window: &WebviewWindow, script: &str) -> Result<(), String> {
    window.eval(script).map_err(|error| error.to_string())
}

pub fn press(app: &AppHandle, selector: &str) -> Result<(), String> {
    let script = format!("document.querySelector(`{selector}`).click()");
    eval(&main_window(app)?, &script)
}

pub async fn wait_for(
    app: &AppHandle,
    selector: &str,
    answers: &[&str],
) -> Result<String, String> {
    watch(app, &text_script(selector), answers, SCREEN_LOOKS).await
}

pub async fn wait_for_script(
    app: &AppHandle,
    script: &str,
    answer: &str,
) -> Result<String, String> {
    watch(app, script, &[answer], SCREEN_LOOKS).await
}

pub async fn wait_for_toast(
    app: &AppHandle,
    answers: &[&str],
) -> Result<String, String> {
    watch(app, &text_script(TOAST), answers, LONG_LOOKS).await
}

pub fn scroll_to(app: &AppHandle, selector: &str) -> Result<(), String> {
    let found = format!("document.querySelector(`{selector}`)");
    eval(&main_window(app)?, &format!("{found}?.scrollIntoView()"))
}

pub fn press_and_note(
    app: &AppHandle,
    button: &str,
    place: &str,
) -> Result<(), String> {
    let text = text_script(place);
    let note = format!("setTimeout(() => {{ {NOTED} = {text}; }})");
    press(app, button)?;
    eval(&main_window(app)?, &note)
}

pub fn close_toast(app: &AppHandle) -> Result<(), String> {
    let script = format!("document.querySelector(`{TOAST} button`)?.click()");
    eval(&main_window(app)?, &script)
}

pub async fn wait_until_shown(
    app: &AppHandle,
    label: &str,
) -> Result<WebviewWindow, String> {
    for _ in 0..LONG_LOOKS {
        if let Some(window) = app.get_webview_window(label)
            && window.is_visible().unwrap_or_default()
        {
            return Ok(window);
        }
        tokio::time::sleep(POLL_INTERVAL).await;
    }
    Err(format!("{label} never came up"))
}

pub fn list_books_of(app: &AppHandle, store: Store) -> Result<(), String> {
    let code = store_code(store);
    let separate = "const menu = document.querySelector('select.grouping');
        menu.value = 'none';
        menu.dispatchEvent(new Event('change', { bubbles: true }));";
    eval(&main_window(app)?, separate)?;
    press(app, &format!(".store-chip[data-store='{code}']"))
}

pub fn first_book_of(store: Store) -> String {
    format!(".shelf .book .links .badge.{}", store_code(store))
}

fn text_script(selector: &str) -> String {
    format!("(document.querySelector(`{selector}`)?.innerText ?? '')")
}

async fn watch(
    app: &AppHandle,
    script: &str,
    answers: &[&str],
    looks: u32,
) -> Result<String, String> {
    let main = main_window(app)?;
    let mut told = String::new();
    for _ in 0..looks {
        tokio::time::sleep(POLL_INTERVAL).await;
        told = ask_page(&main, script)
            .await
            .map_err(|error| error.to_string())?;
        if answers.iter().any(|answer| told.contains(answer)) {
            return Ok(told);
        }
    }
    Err(format!("the screen says {told}"))
}

pub async fn settle(time: Duration) {
    tokio::time::sleep(time).await;
}
