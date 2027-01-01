use hondana_adapters::desktop::store_code;
use hondana_adapters::presenter::{HelpTopic, StoreWindow, Words};
use hondana_domain::Store;
use leptos::prelude::*;

use super::help::Help;
use super::state::AppState;

#[component]
pub(super) fn ImportPanel(shelf: AppState) -> impl IntoView {
    let store_tiles = Store::ALL
        .map(|store| view! { <StoreTile shelf=shelf store=store /> })
        .collect_view();
    view! {
        <section class="card import">
            <div class="card-head">
                <h2>{Words::IMPORT_HEADING}</h2>
                <Help shelf=shelf topic=HelpTopic::IMPORT />
                <span class="card-head-spacer"></span>
                <Help shelf=shelf topic=HelpTopic::LOGIN />
            </div>
            <div class="store-tiles">{store_tiles}</div>
            <Show when=move || !shelf.has_books()>
                <FirstSteps />
            </Show>
        </section>
    }
}

#[component]
fn FirstSteps() -> impl IntoView {
    let steps = Words::FIRST_STEPS
        .map(|step| view! { <li>{step}</li> })
        .collect_view();
    view! {
        <ol class="first-steps">{steps}</ol>
        <p class="login-is-yours">{Words::LOGIN_IS_YOURS}</p>
    }
}

#[component]
fn StoreTile(shelf: AppState, store: Store) -> impl IntoView {
    let code = store_code(store);
    view! {
        <div class="store-tile" data-store=code>
            <div class="store-meta">
                <div class="store-title">
                    <span class="store-name">
                        <span class="dot" data-store=code></span>
                        {store.label()}
                    </span>
                    <LoginMark shelf=shelf store=store />
                </div>
                <LoginButton shelf=shelf store=store />
            </div>
            <button
                class="store-collect primary"
                data-store=code
                prop:disabled=move || shelf.reading.get()
                on:click=move |_| shelf.collect_from_store(store)
            >
                {StoreWindow::collect_label(store)}
            </button>
        </div>
    }
}

#[component]
fn LoginMark(shelf: AppState, store: Store) -> impl IntoView {
    let state =
        Memo::new(move |_| shelf.logins.with(|board| board.state(store)));
    view! {
        <span class="login-state" data-login=move || state.get().key()>
            {move || state.get().label()}
        </span>
    }
}

#[component]
fn LoginButton(shelf: AppState, store: Store) -> impl IntoView {
    view! {
        <button
            class="store-login secondary"
            data-store=store_code(store)
            on:click=move |_| shelf.open_store_window(store)
        >
            {move || StoreWindow::login_label(store, shelf.is_signed_in(store))}
        </button>
    }
}
