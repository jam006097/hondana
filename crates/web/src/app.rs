mod banners;
mod cards;
mod choices;
mod hand;
mod help;
mod import_panel;
mod keys;
mod series;
mod settings;
mod shelf_panel;
mod state;
mod toolbar;
mod updates;

use hondana_adapters::presenter::{
    APP_NAME, HelpTopic, PRIVACY_LINE, TAGLINE, Words,
};
use leptos::ev;
use leptos::prelude::*;

use self::banners::Toasts;
use self::help::Help;
use self::import_panel::ImportPanel;
use self::settings::SettingsPanel;
use self::shelf_panel::ShelfPanel;
use self::state::{AppState, start_desktop_helpers};
use self::updates::UpdateBanner;

fn close_help_with_escape(shelf: AppState) {
    let escape = window_event_listener(ev::keydown, move |event| {
        if event.key() == "Escape" {
            shelf.help.set(None);
        }
    });
    on_cleanup(move || escape.remove());
}

#[component]
pub fn App() -> impl IntoView {
    let shelf = AppState::open();
    close_help_with_escape(shelf);
    start_desktop_helpers(shelf);
    view! {
        <SiteHeader shelf=shelf />
        <main>
            <UpdateBanner shelf=shelf />
            <Show when=move || !shelf.has_books()>
                <ImportPanel shelf=shelf />
            </Show>
            <ShelfPanel shelf=shelf />
            <Show when=move || shelf.has_books()>
                <ImportPanel shelf=shelf />
            </Show>
            <SettingsPanel shelf=shelf />
        </main>
        <Toasts shelf=shelf />
        <SiteFooter />
    }
}

#[component]
fn SiteHeader(shelf: AppState) -> impl IntoView {
    view! {
        <header class="site-header">
            <div class="brand">
                <img
                    class="brand-icon"
                    src="icon.png"
                    alt=""
                    width="36"
                    height="36"
                />
                <div>
                    <h1>{APP_NAME}</h1>
                    <p class="lead">{TAGLINE}</p>
                </div>
            </div>
            <Help shelf=shelf topic=HelpTopic::PRIVACY />
        </header>
    }
}

#[component]
fn SiteFooter() -> impl IntoView {
    view! {
        <footer class="site-footer">
            <p>{PRIVACY_LINE}</p>
            <p>{Words::TRADEMARKS}</p>
            <p>
                <a class="licenses" href="licenses.html">
                    {Words::LICENSES_LINK}
                </a>
            </p>
        </footer>
    }
}
