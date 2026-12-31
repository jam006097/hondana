use hondana_adapters::desktop::store_code;
use hondana_adapters::presenter::{HelpTopic, Notice, REFRESH_HINT, StoreWindow, Words};
use hondana_domain::Store;
use leptos::prelude::*;

use super::help::Help;
use super::state::AppState;

#[component]
pub(super) fn ImportPanel(shelf: AppState) -> impl IntoView {
    let store_tiles = Store::ALL
        .into_iter()
        .map(|store| {
            view! {
                <div class="store-tile" data-store=store_code(store)>
                    <div class="store-meta">
                        <span class="store-name"><span class="dot" data-store=store_code(store)></span>{store.label()}</span>
                        <button class="store-login secondary" data-store=store_code(store) on:click=move |_| shelf.open_store_window(store)>
                            {StoreWindow::login_label(store)}
                        </button>
                    </div>
                    <button
                        class="store-collect primary"
                        data-store=store_code(store)
                        prop:disabled=move || shelf.reading.get()
                        on:click=move |_| shelf.collect_from_store(store)
                    >
                        {StoreWindow::collect_label(store)}
                    </button>
                </div>
            }
        })
        .collect_view();
    let fold_open = move || !shelf.has_books();

    view! {
        <section class="card import">
            <div class="card-head">
                <h2>{Words::IMPORT_HEADING}</h2>
                <Help shelf=shelf topic=HelpTopic::Import />
                <span class="card-head-spacer"></span>
                <Help shelf=shelf topic=HelpTopic::Login />
            </div>
            <div class="store-tiles">{store_tiles}</div>
            <details class="how-to" prop:open=fold_open>
                <summary>{Words::HOW_TO_SUMMARY}</summary>
                <p>{Words::HOW_TO_BODY}</p>
            </details>
            <p class="refresh-hint">{REFRESH_HINT}</p>
            <p class=move || shelf.notice.with(Notice::css_class) role="status">
                {move || shelf.notice.with(|n| n.text().to_owned())}
            </p>
        </section>
    }
}
