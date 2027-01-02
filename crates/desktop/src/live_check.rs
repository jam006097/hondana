mod screen;

use std::io::Write;
use std::time::Duration;

use hondana_adapters::desktop::{
    CollectError, LoginNews, LoginReport, POLL_INTERVAL, READER_LOOK_SCRIPT,
    UpdateError, judge_reader_look, library_page_url, parse_store_code,
    reader_window_label, store_code, store_window_label,
};
use hondana_adapters::presenter::{
    LoginState, Notice, Refresh, StoreWindow, UpdateNotice,
};
use hondana_domain::{Store, StoreChange};
use tauri::{AppHandle, Manager, WebviewWindow};

use crate::checking::{
    UNREACHABLE_CHECK, UPDATE_CHECK, checking, starts_signed_out,
};
use crate::login::{self, looking_window_label};
use crate::store_pages::store_window;
use crate::windows::{ask_page, ensure_on_store, page_window};
use screen::{
    main_window, press, settle, wait_for, wait_until_gone, wait_until_open,
    wait_until_shown,
};

const MENU_CHECK: &str = "HONDANA_PRESS_MENU";
const GROWING_KINDLE: &str = "HONDANA_LIVE_CHECK_GROWS";
const ENDING_LOGIN: &str = "HONDANA_LIVE_CHECK_LOGIN_ENDS";
const OPENING_TOAST: &str = ".toast.opening";
const NO_OPENING_TOAST: &str =
    "String(document.querySelector('.toast.opening') === null)";
const REFRESH_BUTTON: &str = "button.refresh-list";
const REFRESHED: [&str; 2] = [Refresh::DONE, Refresh::STOPPED];
const STORES_TO_CHECK: &str = "HONDANA_LIVE_CHECK";
const VERSION_ROW: &str = ".setting-row.version";
const VERSION_BUTTON: &str = ".setting-row.version button";
const BANNER_BUTTON: &str = ".banner.update .install-update";
const UPDATE_WAITS_SCRIPT: &str =
    "String(document.querySelector('.install-update').disabled)";
const PASS_BY_LIBRARY_SCRIPT: &str =
    "history.replaceState(null, '', '/kindle-library')";
const SHOW_LOGIN_PAGE_SCRIPT: &str =
    "history.replaceState(null, '', '/landing')";
const LOGIN_PAGE: &str = "/landing";
const LOGIN_PAGE_SETTLES_IN: Duration = Duration::from_secs(5);
const PASSES_BY_IN: Duration = Duration::from_millis(1200);
const AT_ONCE: Duration = Duration::from_millis(300);
const READER_LOOKS: u32 = 40;
const READER_LOOKS_AFTER_LOGIN: u32 = 120;
const READER_TELLS_IN: Duration = Duration::from_secs(4);

fn report(line: &str) {
    let _written = writeln!(std::io::stdout(), "live-check {line}");
}

pub fn start_if_asked(app: &AppHandle) {
    if checking(UPDATE_CHECK) {
        start_update_check(app.clone());
    }
    let Ok(stores) = std::env::var(STORES_TO_CHECK) else {
        return;
    };
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let mut passed = passes("update", &check_version(&app).await);
        for name in stores.split_whitespace() {
            passed &= passes(name, &check_named(&app, name).await);
        }
        app.exit(i32::from(!passed));
    });
}

fn start_update_check(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        let refused = check_refused_update(&app).await;
        app.exit(i32::from(!passes("update-refused", &refused)));
    });
}

fn passes(name: &str, outcome: &Result<(), String>) -> bool {
    match outcome {
        Ok(()) => report(&format!("{name} ok")),
        Err(reason) => report(&format!("{name} FAILED {reason}")),
    }
    outcome.is_ok()
}

async fn check_refused_update(app: &AppHandle) -> Result<(), String> {
    refused_after(app, BANNER_BUTTON).await?;
    refused_after(app, VERSION_BUTTON).await
}

async fn refused_after(app: &AppHandle, button: &str) -> Result<(), String> {
    wait_for(app, BANNER_BUTTON, &[UpdateNotice::BUTTON]).await?;
    screen::close_toast(app)?;
    press(app, button)?;
    let refused = UpdateError::InstallFailed.to_string();
    screen::wait_for_toast(app, &[&refused]).await?;
    wait_for(app, VERSION_ROW, &[&refused]).await?;
    screen::wait_for_script(app, UPDATE_WAITS_SCRIPT, "false").await?;
    Ok(())
}

async fn check_version(app: &AppHandle) -> Result<(), String> {
    wait_for(app, VERSION_ROW, &[UpdateNotice::CHECK_BUTTON]).await?;
    if checking(MENU_CHECK) {
        comes_back_from_the_menu(app).await?;
    }
    screen::press_and_note(app, VERSION_BUTTON, VERSION_ROW)?;
    let checking = UpdateNotice::CHECKING;
    screen::wait_for_script(app, screen::NOTED, checking).await?;
    wait_for(app, VERSION_ROW, &[UpdateNotice::LATEST]).await?;
    Ok(())
}

async fn comes_back_from_the_menu(app: &AppHandle) -> Result<(), String> {
    let told = wait_for(app, VERSION_ROW, &[UpdateNotice::LATEST]).await?;
    report(&format!("menu says {told}"));
    if main_window(app)?.is_minimized().unwrap_or(true) {
        return Err(String::from("the window stayed in the Dock"));
    }
    Ok(())
}

async fn check_login_state(
    app: &AppHandle,
    store: Store,
    expected: LoginState,
) -> Result<(), String> {
    let code = store_code(store);
    let mark = format!("[data-store='{code}'] .login-state");
    wait_for(app, &mark, &[expected.label()]).await?;
    report(&format!("{code} says {}", expected.label()));
    Ok(())
}

fn state_at_start() -> LoginState {
    if checking(UNREACHABLE_CHECK) {
        LoginState::Unknown
    } else if starts_signed_out() {
        LoginState::SignedOut
    } else {
        LoginState::SignedIn
    }
}

async fn check_named(app: &AppHandle, name: &str) -> Result<(), String> {
    let store = parse_store_code(name).map_err(|error| error.to_string())?;
    check_login_state(app, store, state_at_start()).await?;
    a_page_that_failed_is_not_a_closed_window(app, store)?;
    if !starts_signed_out() {
        return reads_and_opens(app, store).await;
    }
    asks_to_log_in(app, store).await?;
    match store {
        Store::Kindle => stays_signed_out_when_closed(app, store).await,
        Store::Kobo | Store::Honto => Ok(()),
    }
}

fn a_page_that_failed_is_not_a_closed_window(
    app: &AppHandle,
    store: Store,
) -> Result<(), String> {
    if !checking(UNREACHABLE_CHECK) {
        return Ok(());
    }
    let window = app
        .get_webview_window(store_window_label(store))
        .ok_or("the store window is gone")?;
    match ensure_on_store(&window, store) {
        Err(CollectError::WINDOW_GONE) => {
            Err(String::from("a window with no page counts as closed"))
        }
        _ => Ok(()),
    }
}

fn press_store(
    app: &AppHandle,
    button: &str,
    store: Store,
) -> Result<(), String> {
    let code = store_code(store);
    press(app, &format!("{button}[data-store='{code}']"))
}

async fn reads_the_shelf(app: &AppHandle, store: Store) -> Result<(), String> {
    press_store(app, ".store-collect", store)?;
    let read = [Notice::info("").mark(), Notice::guide("").mark()];
    let ends = [read[0], read[1], Notice::error("").mark()];
    let told = screen::wait_for_toast(app, &ends).await?;
    report(&format!("{} toast {told}", store_code(store)));
    read.iter()
        .any(|mark| told.contains(mark))
        .then_some(())
        .ok_or("the shelf was not read")?;
    check_login_state(app, store, LoginState::SignedIn).await
}

fn every_store_answers() -> bool {
    checking(GROWING_KINDLE) && !checking(UNREACHABLE_CHECK)
}

fn refresh_went_right(store: Store, told: &str) -> bool {
    if store == Store::Kindle && checking(GROWING_KINDLE) {
        let one_more = StoreChange { added: 1, gone: 0 };
        return told.contains(&Refresh::change_words(store, one_more));
    }
    let named = |shown: Store| told.contains(&format!("{} ", shown.label()));
    let kindle_too = !every_store_answers() || named(Store::Kindle);
    told.contains(Refresh::DONE) && named(store) && kindle_too
}

async fn refreshes_the_shelf(
    app: &AppHandle,
    store: Store,
) -> Result<(), String> {
    if store != Store::Kindle && every_store_answers() {
        check_login_state(app, Store::Kindle, LoginState::SignedIn).await?;
    }
    press(app, REFRESH_BUTTON)?;
    let told = screen::wait_for_toast(app, &REFRESHED).await?;
    report(&format!("{} refresh {told}", store_code(store)));
    refresh_went_right(store, &told)
        .then_some(())
        .ok_or_else(|| format!("the refresh left out {}", store_code(store)))
}

async fn reads_and_refreshes(
    app: &AppHandle,
    store: Store,
) -> Result<(), String> {
    reads_the_shelf(app, store).await?;
    refreshes_the_shelf(app, store).await
}

async fn reads_and_opens(app: &AppHandle, store: Store) -> Result<(), String> {
    reads_and_refreshes(app, store).await?;
    opens_a_book(app, store).await?;
    opens_again_after_closing(app, store).await?;
    follows_the_login(app, store).await
}

async fn follows_the_login(
    app: &AppHandle,
    store: Store,
) -> Result<(), String> {
    if store == Store::Kindle && !checking(UNREACHABLE_CHECK) {
        learns_from_a_closed_reader(app, store).await?;
    }
    if checking(ENDING_LOGIN) {
        opens_after_the_login_ends(app, store).await?;
    }
    Ok(())
}

fn switch_login(
    window: &WebviewWindow,
    store: Store,
    to: &str,
) -> Result<(), String> {
    let host = library_page_url(store)
        .split('/')
        .nth(2)
        .ok_or("the store has no host")?;
    let page = format!("https://{host}/hondana-fake/sign-{to}");
    let page = page.parse().map_err(|_| "the switch page is not a page")?;
    window.navigate(page).map_err(|error| error.to_string())
}

async fn ends_the_login(app: &AppHandle, store: Store) -> Result<(), String> {
    let shelf = store_window(app, store).map_err(|error| error.to_string())?;
    switch_login(&shelf, store, "out")?;
    if let Some(reader) = app.get_webview_window(reader_window_label(store)) {
        reader.close().map_err(|error| error.to_string())?;
    }
    settle(PASSES_BY_IN).await;
    Ok(())
}

async fn opens_after_the_login_ends(
    app: &AppHandle,
    store: Store,
) -> Result<(), String> {
    ends_the_login(app, store).await?;
    press_first_book(app, store).await?;
    logs_in_and_opens(app, store).await?;
    report(&format!("{} opened after logging in", store_code(store)));
    Ok(())
}

async fn logs_in_and_opens(
    app: &AppHandle,
    store: Store,
) -> Result<(), String> {
    let asked = StoreWindow::login_to_read_notice(store);
    wait_for(app, OPENING_TOAST, &[&asked]).await?;
    let reader = wait_until_shown(app, reader_window_label(store)).await?;
    wait_for_login_page(&reader, store).await?;
    settle(LOGIN_PAGE_SETTLES_IN).await;
    switch_login(&reader, store, "in")?;
    judge_reader_within(&reader, store, READER_LOOKS_AFTER_LOGIN).await?;
    screen::wait_for_script(app, NO_OPENING_TOAST, "true").await?;
    Ok(())
}

async fn wait_for_login_page(
    reader: &WebviewWindow,
    store: Store,
) -> Result<(), String> {
    for _ in 0..READER_LOOKS {
        let page = reader.url().map_err(|error| error.to_string())?;
        let shown = LoginReport::from_page(store, page.as_str());
        if shown.is_some_and(|report| report.news == LoginNews::LoginPageShown)
        {
            return Ok(());
        }
        settle(POLL_INTERVAL).await;
    }
    Err(String::from("the reader never showed the login page"))
}

async fn opens_again_after_closing(
    app: &AppHandle,
    store: Store,
) -> Result<(), String> {
    if store == Store::Kindle {
        return Ok(());
    }
    let reader = wait_until_shown(app, reader_window_label(store)).await?;
    reader.close().map_err(|error| error.to_string())?;
    screen::wait_until_hidden(&reader).await?;
    opens_a_book(app, store).await?;
    report(&format!("{} opened again", store_code(store)));
    Ok(())
}

async fn learns_from_a_closed_reader(
    app: &AppHandle,
    store: Store,
) -> Result<(), String> {
    let shelf = app
        .get_webview_window(store_window_label(store))
        .ok_or("the store window is gone")?;
    settle(READER_TELLS_IN).await;
    screen::eval(&shelf, SHOW_LOGIN_PAGE_SCRIPT)?;
    check_login_state(app, store, LoginState::SignedOut).await?;
    let label = reader_window_label(store);
    close(&wait_until_shown(app, label).await?)?;
    settle(PASSES_BY_IN).await;
    pass_through_a_reader(app, store, label).await?;
    check_login_state(app, store, LoginState::SignedIn).await
}

async fn pass_through_a_reader(
    app: &AppHandle,
    store: Store,
    label: &str,
) -> Result<(), String> {
    let page = library_page_url(store);
    let reader = page_window(app, label, label, page, login::follow)
        .map_err(|error| error.to_string())?;
    settle(PASSES_BY_IN).await;
    close(&reader)?;
    settle(AT_ONCE).await;
    let shelf = store_window(app, store).map_err(|error| error.to_string())?;
    looks_again(app, store).await?;
    let stayed = shelf.url().map_err(|error| error.to_string())?;
    if stayed.path() == LOGIN_PAGE {
        Ok(())
    } else {
        Err(String::from("looking again moved the store window"))
    }
}

async fn looks_again(app: &AppHandle, store: Store) -> Result<(), String> {
    let label = looking_window_label(store);
    wait_until_open(app, &label).await?;
    wait_until_gone(app, &label).await
}

async fn press_first_book(app: &AppHandle, store: Store) -> Result<(), String> {
    screen::list_books_of(app, store)?;
    let book = screen::first_book_of(store);
    settle(AT_ONCE).await;
    screen::scroll_to(app, &book)?;
    wait_for(app, &book, &[store.label()]).await?;
    press(app, &book)
}

async fn opens_a_book(app: &AppHandle, store: Store) -> Result<(), String> {
    press_first_book(app, store).await?;
    let reader = wait_until_shown(app, reader_window_label(store)).await?;
    judge_reader(&reader, store).await
}

async fn asks_to_log_in(app: &AppHandle, store: Store) -> Result<(), String> {
    press_store(app, ".store-collect", store)?;
    let asked = StoreWindow::login_needed_notice(store);
    screen::wait_for_toast(app, &[&asked]).await?;
    let window = wait_until_shown(app, store_window_label(store)).await?;
    window.hide().map_err(|error| error.to_string())?;
    press_store(app, ".store-login", store)?;
    wait_until_shown(app, store_window_label(store)).await?;
    Ok(())
}

async fn stays_signed_out_when_closed(
    app: &AppHandle,
    store: Store,
) -> Result<(), String> {
    let window = pass_by_library(app, store).await?;
    close(&window)?;
    looks_again(app, store).await?;
    check_login_state(app, store, LoginState::SignedOut).await?;
    let again = store_window(app, store).map_err(|error| error.to_string())?;
    old_window_ends_at_once(app, store, &again).await
}

async fn pass_by_library(
    app: &AppHandle,
    store: Store,
) -> Result<WebviewWindow, String> {
    let window = app
        .get_webview_window(store_window_label(store))
        .ok_or("the login window is gone")?;
    settle(LOGIN_PAGE_SETTLES_IN).await;
    screen::eval(&window, PASS_BY_LIBRARY_SCRIPT)?;
    settle(PASSES_BY_IN).await;
    let passed = window.url().map_err(|error| error.to_string())?;
    if passed.as_str() == library_page_url(store) {
        Ok(window)
    } else {
        Err(String::from("could not pass by the library"))
    }
}

fn close(window: &WebviewWindow) -> Result<(), String> {
    window.destroy().map_err(|error| error.to_string())
}

async fn old_window_ends_at_once(
    app: &AppHandle,
    store: Store,
    window: &WebviewWindow,
) -> Result<(), String> {
    close(window)?;
    settle(AT_ONCE).await;
    store_window(app, store).map_err(|error| error.to_string())?;
    if window.is_visible().is_ok() {
        return Err(String::from("the closed window still answers"));
    }
    report("reopened at once, the old window is gone");
    Ok(())
}

async fn judge_reader(
    window: &WebviewWindow,
    store: Store,
) -> Result<(), String> {
    judge_reader_within(window, store, READER_LOOKS).await
}

async fn judge_reader_within(
    window: &WebviewWindow,
    store: Store,
    looks: u32,
) -> Result<(), String> {
    let mut judged = Err("the reader was never looked at");
    let mut last = String::new();
    for _ in 0..looks {
        settle(POLL_INTERVAL).await;
        let look = ask_page(window, READER_LOOK_SCRIPT)
            .await
            .map_err(|error| error.to_string())?;
        judged = judge_reader_look(store, &look);
        if judged.is_ok() {
            report(&format!("{} reader {look}", store_code(store)));
            break;
        }
        last = look;
    }
    judged.map_err(|why| format!("{why} {last}"))
}
