use hondana_adapters::presenter::{HelpTopic, Notice, PERSIST_LABEL, Words, clear_button_label};
use hondana_application::clear_library;
use leptos::ev;
use leptos::prelude::*;

use super::help::Help;
use super::state::AppState;
use crate::device_storage::BrowserRepository;

#[component]
pub(super) fn SettingsPanel(shelf: AppState) -> impl IntoView {
    let persist = RwSignal::new(shelf.repo.with_value(BrowserRepository::persists));
    let toggle_persist = move |event: ev::Event| {
        let on = event_target_checked(&event);
        let result = shelf.repo.try_update_value(|r| r.set_persist(on));
        match result {
            Some(Ok(())) => {
                persist.set(on);
                shelf
                    .notice
                    .set(Notice::info(if on { Words::SAVING_ON } else { Words::SAVING_OFF }));
            }
            Some(Err(error)) => shelf.notice.set(Notice::error(error.to_string())),
            None => shelf.notice.set(Notice::error(Words::SETTING_FAILED)),
        }
    };

    let clear_armed = RwSignal::new(false);
    let clear_all = move |_| {
        if !clear_armed.get_untracked() {
            clear_armed.set(true);
            return;
        }
        clear_armed.set(false);
        let result = shelf.repo.try_update_value(clear_library);
        shelf.notice.set(match result {
            Some(Ok(())) => Notice::info(Words::CLEARED),
            Some(Err(error)) => Notice::error(error.to_string()),
            None => Notice::error(Words::CLEAR_FAILED),
        });
        shelf.pending.set(None);
        shelf.refresh();
    };

    view! {
        <section class="card settings">
            <h2>{Words::SETTINGS_HEADING}</h2>
            <div class="setting-row">
                <label class="switch-label">
                    <input class="persist switch" type="checkbox" role="switch" prop:checked=move || persist.get() on:change=toggle_persist />
                    <span>{PERSIST_LABEL}</span>
                </label>
                <Help shelf=shelf topic=HelpTopic::Saving />
            </div>
            <div class="setting-row">
                <button class="danger" on:click=clear_all>{move || clear_button_label(clear_armed.get())}</button>
                <Help shelf=shelf topic=HelpTopic::Clear />
            </div>
        </section>
    }
}
