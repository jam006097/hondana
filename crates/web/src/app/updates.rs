use hondana_adapters::presenter::{
    HelpTopic, Notice, UpdateNotice, UpdateState, version_label,
};
use leptos::html::Div;
use leptos::prelude::*;
use leptos::task::spawn_local;

use super::help::Help;
use super::state::AppState;
use crate::desktop_bridge;

type Progress = RwSignal<UpdateState>;

fn advance(update: Progress, step: impl FnOnce(UpdateState) -> UpdateState) {
    update.update(|state| *state = step(std::mem::take(state)));
}

fn check(update: Progress) {
    update.set(UpdateState::Checking);
    spawn_local(async move {
        let reply = desktop_bridge::check_for_update().await;
        advance(update, |state| state.checked(reply));
    });
}

fn install(shelf: AppState) {
    advance(shelf.update, UpdateState::installing);
    shelf.notice.set(Notice::progress(UpdateNotice::INSTALLING));
    spawn_local(async move {
        if let Err(reason) = desktop_bridge::install_update().await {
            shelf.notice.set(Notice::error(reason.as_str()));
            advance(shelf.update, |state| state.install_failed(reason));
        }
    });
}

fn is_offered(update: Progress) -> bool {
    update.with_untracked(|state| state.offered().is_some())
}

fn check_if_idle(update: Progress) {
    if !is_offered(update) && !update.with_untracked(UpdateState::is_busy) {
        check(update);
    }
}

fn press(shelf: AppState) {
    if is_offered(shelf.update) {
        install(shelf);
    } else {
        check_if_idle(shelf.update);
    }
}

fn check_at_start(update: Progress) {
    spawn_local(async move {
        if let Ok(found) = desktop_bridge::check_for_update().await {
            advance(update, |state| state.found_at_start(found));
        }
    });
}

#[component]
pub(super) fn UpdateBanner(shelf: AppState) -> impl IntoView {
    check_at_start(shelf.update);
    let busy = move || shelf.update.with(UpdateState::is_busy);
    let offered = Memo::new(move |_| {
        shelf
            .update
            .with(|state| state.offered().map(UpdateNotice::available))
    });
    let banner = move |text: String| {
        view! {
            <section class="banner update" role="status">
                <p>{text}</p>
                <button
                    class="install-update primary"
                    prop:disabled=busy
                    on:click=move |_| install(shelf)
                >
                    {UpdateNotice::BUTTON}
                </button>
            </section>
        }
    };
    move || offered.get().map(banner)
}

fn follow_the_menu(update: Progress, row: NodeRef<Div>) {
    desktop_bridge::on_menu_check(move || {
        if let Some(row) = row.get_untracked() {
            row.scroll_into_view();
        }
        check_if_idle(update);
    });
}

#[component]
pub(super) fn VersionRow(shelf: AppState) -> impl IntoView {
    let row = NodeRef::<Div>::new();
    let busy = move || shelf.update.with(UpdateState::is_busy);
    follow_the_menu(shelf.update, row);
    view! {
        <div class="setting-row version" node_ref=row>
            <VersionText update=shelf.update />
            <button
                class="secondary"
                prop:disabled=busy
                on:click=move |_| press(shelf)
            >
                {move || shelf.update.with(UpdateState::button_label)}
            </button>
            <Help shelf=shelf topic=HelpTopic::UPDATE />
        </div>
    }
}

#[component]
fn VersionText(update: Progress) -> impl IntoView {
    let running = RwSignal::new(None::<String>);
    spawn_local(async move {
        running.set(desktop_bridge::running_version().await);
    });
    let status = Memo::new(move |_| update.with(UpdateState::status));
    view! {
        <div class="version-text">
            <span class="version-name">
                {move || version_label(running.get().as_deref())}
            </span>
            <span
                class="version-status"
                class=("notice-error", move || status.get().is_error())
                role="status"
            >
                {move || status.get().text().to_owned()}
            </span>
        </div>
    }
}
