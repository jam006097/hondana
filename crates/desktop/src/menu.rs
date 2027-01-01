use hondana_adapters::desktop::MENU_CHECK_EVENT;
use hondana_adapters::presenter::UpdateNotice;
use tauri::menu::{HELP_SUBMENU_ID, Menu, MenuEvent, MenuItem};
use tauri::{AppHandle, Emitter, Manager};

use crate::{MAIN_WINDOW, bring_forward};

fn add_check_item(app: &AppHandle) -> tauri::Result<()> {
    let menu = Menu::default(app)?;
    if let Some(kind) = menu.get(HELP_SUBMENU_ID)
        && let Some(help) = kind.as_submenu()
    {
        help.append(&MenuItem::with_id(
            app,
            MENU_CHECK_EVENT,
            UpdateNotice::MENU_ITEM,
            true,
            None::<&str>,
        )?)?;
    }
    app.set_menu(menu).map(|_| ())
}

fn choose(app: &AppHandle, event: &MenuEvent) {
    if event.id() == MENU_CHECK_EVENT {
        show_version(app);
    }
}

#[cfg(debug_assertions)]
pub fn press_check_item(app: &AppHandle) -> Option<()> {
    let help = app.menu()?.get(HELP_SUBMENU_ID)?;
    let item = help.as_submenu()?.get(MENU_CHECK_EVENT)?;
    let id = item.id().clone();
    choose(app, &MenuEvent { id });
    Some(())
}

fn show_version(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN_WINDOW) {
        let _shown = bring_forward(&window);
    }
    let _told = app.emit_to(MAIN_WINDOW, MENU_CHECK_EVENT, ());
}

pub fn install(app: &AppHandle) -> tauri::Result<()> {
    if cfg!(target_os = "macos") {
        add_check_item(app)?;
        app.on_menu_event(|app, event| choose(app, &event));
    }
    Ok(())
}
