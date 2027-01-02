use hondana_adapters::presenter::{
    HelpTopic, Notice, PERSIST_LABEL, Words, clear_button_label,
};
use hondana_application::{RepositoryError, clear_library};
use leptos::prelude::*;
use web_sys::HtmlInputElement;

use super::hand::forget_all;
use super::help::Help;
use super::state::AppState;
use super::updates::VersionRow;
use crate::device_storage::BrowserRepository;

fn outcome(
    result: Option<Result<(), RepositoryError>>,
    done: &'static str,
    failed: &'static str,
) -> Notice {
    match result {
        Some(Ok(())) => Notice::info(done),
        Some(Err(error)) => Notice::error(error.to_string()),
        None => Notice::error(failed),
    }
}

fn switch_saving(
    shelf: AppState,
    persist: RwSignal<bool>,
    switch: &HtmlInputElement,
) {
    keep_saving(shelf, persist, switch.checked());
    switch.set_checked(persist.get_untracked());
}

fn keep_saving(shelf: AppState, persist: RwSignal<bool>, on: bool) {
    let result = shelf.repo.try_update_value(|r| r.set_persist(on));
    if matches!(result, Some(Ok(()))) {
        persist.set(on);
    }
    let done = if on {
        Words::SAVING_ON
    } else {
        Words::SAVING_OFF
    };
    shelf
        .notice
        .set(outcome(result, done, Words::SETTING_FAILED));
}

fn clear_when_armed(shelf: AppState, armed: RwSignal<bool>) {
    if !armed.get_untracked() {
        armed.set(true);
        return;
    }
    armed.set(false);
    shelf.note_cleared();
    let result = shelf.repo.try_update_value(|r| {
        clear_library(r)?;
        r.change_hand(forget_all)
    });
    let notice = outcome(result, Words::CLEARED, Words::CLEAR_FAILED);
    shelf.notice.set(notice);
    shelf.refresh();
}

#[component]
pub(super) fn SettingsPanel(shelf: AppState) -> impl IntoView {
    let armed = RwSignal::new(false);
    view! {
        <section class="card settings">
            <h2>{Words::SETTINGS_HEADING}</h2>
            <div class="setting-row">
                <SavingSwitch shelf=shelf />
                <Help shelf=shelf topic=HelpTopic::SAVING />
            </div>
            <div class="setting-row">
                <button
                    class="danger"
                    on:click=move |_| clear_when_armed(shelf, armed)
                >
                    {move || clear_button_label(armed.get())}
                </button>
                <Help shelf=shelf topic=HelpTopic::CLEAR />
            </div>
            <ResetHand shelf=shelf />
            <VersionRow shelf=shelf />
        </section>
    }
}

#[component]
fn SavingSwitch(shelf: AppState) -> impl IntoView {
    let persist =
        RwSignal::new(shelf.repo.with_value(BrowserRepository::persists));
    view! {
        <label class="switch-label">
            <input
                class="persist switch"
                type="checkbox"
                role="switch"
                prop:checked=move || persist.get()
                on:change=move |event| {
                    switch_saving(shelf, persist, &event_target(&event));
                }
            />
            <span>{PERSIST_LABEL}</span>
        </label>
    }
}

#[component]
fn ResetHand(shelf: AppState) -> impl IntoView {
    let reset = move |_| {
        shelf.change_hand(|hand, _| forget_all(hand), Words::HAND_UNDONE);
    };
    move || {
        shelf.has_hand_changes().then(|| {
            view! {
                <div class="setting-row">
                    <button class="reset-hand" on:click=reset>
                        {Words::RESET_HAND}
                    </button>
                </div>
            }
        })
    }
}
