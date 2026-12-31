mod banners;
mod cards;
mod help;
mod import_panel;
mod settings;
mod shelf_panel;
mod state;

use hondana_adapters::presenter::{APP_NAME, HelpTopic, Notice, PRIVACY_LINE, TAGLINE, Words};
use leptos::ev;
use leptos::prelude::*;

use self::banners::{NewBooksBanner, UpdateBanner};
use self::help::Help;
use self::import_panel::ImportPanel;
use self::settings::SettingsPanel;
use self::shelf_panel::ShelfPanel;
use self::state::{AppState, start_desktop_helpers};
use crate::device_storage::BrowserRepository;

#[component]
pub fn App() -> impl IntoView {
    let shelf = AppState {
        repo: StoredValue::new_local(BrowserRepository::open()),
        revision: RwSignal::new(0),
        notice: RwSignal::new(Notice::default()),
        reading: RwSignal::new(false),
        opening: RwSignal::new(Notice::default()),
        opening_busy: RwSignal::new(false),
        help: RwSignal::new(None),
        pending: RwSignal::new(None),
    };
    let escape = window_event_listener(ev::keydown, move |event| {
        if event.key() == "Escape" {
            shelf.help.set(None);
        }
    });
    on_cleanup(move || escape.remove());
    start_desktop_helpers(shelf);

    view! {
        <header class="site-header">
            <div class="brand">
                <img class="brand-icon" src="icon.png" alt="" width="36" height="36" />
                <div>
                    <h1>{APP_NAME}</h1>
                    <p class="lead">{TAGLINE}</p>
                </div>
            </div>
            <Help shelf=shelf topic=HelpTopic::Privacy />
        </header>
        <main>
            <UpdateBanner shelf=shelf />
            <NewBooksBanner shelf=shelf />
            <ImportPanel shelf=shelf />
            <ShelfPanel shelf=shelf />
            <SettingsPanel shelf=shelf />
        </main>
        <footer class="site-footer">
            <p>{PRIVACY_LINE}</p>
            <p>{Words::TRADEMARKS}</p>
            <p><a class="licenses" href="licenses.html">{Words::LICENSES_LINK}</a></p>
        </footer>
    }
}
