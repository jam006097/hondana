use std::time::Duration;

use hondana_adapters::desktop::{POLL_INTERVAL, store_code};
use hondana_domain::Store;
use tauri::{AppHandle, Manager, WebviewWindow};

use crate::windows::{MAIN_WINDOW, ask_page};

const SCREEN_LOOKS: u32 = 40;
const LONG_LOOKS: u32 = 400;
const OPENS_AND_CLOSES_IN: Duration = Duration::from_millis(100);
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

pub async fn wait_until_hidden(window: &WebviewWindow) -> Result<(), String> {
    for _ in 0..SCREEN_LOOKS {
        match window.is_visible() {
            Ok(false) => return Ok(()),
            Ok(true) => tokio::time::sleep(OPENS_AND_CLOSES_IN).await,
            Err(_) => return Err(String::from("closing ended the reader")),
        }
    }
    Err(String::from("the reader did not hide"))
}

async fn wait_until_window(
    app: &AppHandle,
    label: &str,
    open: bool,
) -> Result<(), String> {
    for _ in 0..LONG_LOOKS {
        if app.get_webview_window(label).is_some() == open {
            return Ok(());
        }
        tokio::time::sleep(OPENS_AND_CLOSES_IN).await;
    }
    Err(format!("{label} open: {open} never came"))
}

pub async fn wait_until_open(
    app: &AppHandle,
    label: &str,
) -> Result<(), String> {
    wait_until_window(app, label, true).await
}

pub async fn wait_until_gone(
    app: &AppHandle,
    label: &str,
) -> Result<(), String> {
    wait_until_window(app, label, false).await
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
