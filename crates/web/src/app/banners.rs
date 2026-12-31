use hondana_adapters::presenter::{NewBooks, Notice, UpdateNotice, Words};
use leptos::prelude::*;
use leptos::task::spawn_local;

use super::state::AppState;
use crate::desktop_bridge;

fn install_update(shelf: AppState, installing: RwSignal<bool>) {
    installing.set(true);
    shelf.notice.set(Notice::info(UpdateNotice::INSTALLING));
    spawn_local(async move {
        if let Err(reason) = desktop_bridge::install_update().await {
            shelf.notice.set(Notice::error(reason));
            installing.set(false);
        }
    });
}

#[component]
pub(super) fn UpdateBanner(shelf: AppState) -> impl IntoView {
    let available = RwSignal::new(None::<String>);
    let installing = RwSignal::new(false);
    spawn_local(async move {
        available.set(desktop_bridge::check_for_update().await);
    });
    let banner = move |version: String| {
        view! {
            <section class="banner update" role="status">
                <p>{UpdateNotice::available(&version)}</p>
                <button
                    class="install-update primary"
                    prop:disabled=move || installing.get()
                    on:click=move |_| install_update(shelf, installing)
                >
                    {UpdateNotice::BUTTON}
                </button>
            </section>
        }
    };
    move || available.get().map(banner)
}

#[component]
pub(super) fn NewBooksBanner(shelf: AppState) -> impl IntoView {
    let banner = move |question: String| {
        view! {
            <section class="banner new-books" role="status">
                <p>{question}</p>
                <div class="banner-actions">
                    <button
                        class="decline-new secondary"
                        on:click=move |_| shelf.pending.set(None)
                    >
                        {NewBooks::DECLINE}
                    </button>
                    <button
                        class="accept-new primary"
                        on:click=move |_| shelf.accept_new_books()
                    >
                        {NewBooks::ACCEPT}
                    </button>
                </div>
            </section>
        }
    };
    move || shelf.pending.get().map(|pending| banner(pending.question))
}

fn spinner() -> impl IntoView {
    view! { <span class="spinner" aria-hidden="true"></span> }
}

#[component]
pub(super) fn OpeningNotice(shelf: AppState) -> impl IntoView {
    let shown = move |notice: Notice| {
        let failed = notice.is_error();
        view! {
            <div
                class=("notice-error", failed)
                class="opening"
                role="status"
            >
                {(!failed).then(spinner)}
                <span class="opening-text">{notice.text().to_owned()}</span>
                <button
                    aria-label=Words::CLOSE
                    on:click=move |_| shelf.opening.set(Notice::default())
                >
                    "✕"
                </button>
            </div>
        }
    };
    move || {
        let notice = shelf.opening.get();
        (!notice.is_empty()).then(|| shown(notice))
    }
}
