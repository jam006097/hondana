use hondana_adapters::presenter::{
    ArrivalsModel, BookCardModel, HelpTopic, Refresh, ShelfItemModel, Words,
    counts_text, empty_shelf_message, shown_books,
};
use leptos::prelude::*;

use super::cards::{BookCard, BundleTile};
use super::choices::Choices;
use super::help::Help;
use super::keys::listen_for_keys;
use super::series::{OpenedSeries, SeriesView};
use super::state::AppState;
use super::toolbar::Toolbar;

type Items = Memo<Vec<ShelfItemModel>>;

#[component]
pub(super) fn ShelfPanel(shelf: AppState) -> impl IntoView {
    let choices = Choices::new(shelf);
    let items = choices.items(shelf);
    let opened = OpenedSeries::new();
    let bundle = opened.among(items);
    keep_view_in_step(shelf, choices, opened);
    let inside = move || bundle.with(Option::is_some);
    let series = move |series| {
        view! { <SeriesView series=series shelf=shelf opened=opened items /> }
    };
    view! {
        <section class="card shelf-panel" node_ref=opened.section>
            <div class="browse" prop:hidden=inside>
                <ShelfHead shelf=shelf items=items />
                <Show when=move || shelf.has_books()>
                    <Toolbar shelf=shelf choices=choices items />
                </Show>
                <ArrivalsRow shelf=shelf shown=choices.arrivals(shelf) />
                <RecentRow shelf=shelf recent=choices.recent(shelf) />
                <EmptyShelf shelf=shelf items=items />
                <BookList shelf=shelf items=items opened=opened />
            </div>
            {move || bundle.get().map(series)}
        </section>
    }
}

fn keep_view_in_step(shelf: AppState, choices: Choices, opened: OpenedSeries) {
    listen_for_keys(opened);
    choices.keep_store_in_sight(shelf);
    Effect::new(move || {
        if !shelf.has_books() {
            opened.forget();
            choices.picking.set(false);
        }
    });
}

#[component]
fn ShelfHead(shelf: AppState, items: Items) -> impl IntoView {
    let counts = move || {
        shelf.revision.track();
        counts_text(&shelf.library(), items.with(|list| shown_books(list)))
    };
    view! {
        <div class="card-head">
            <h2>{Words::SHELF_HEADING}</h2>
            <Help shelf=shelf topic=HelpTopic::OPEN_BOOK />
            <span class="card-head-spacer"></span>
            <Show when=move || shelf.has_books()>
                <Help shelf=shelf topic=HelpTopic::REFRESH />
                <RefreshButton shelf=shelf />
            </Show>
        </div>
        <p class="counts muted">{counts}</p>
    }
}

#[component]
fn RefreshButton(shelf: AppState) -> impl IntoView {
    view! {
        <button
            class="refresh-list primary"
            prop:disabled=move || shelf.reading.get()
            on:click=move |_| shelf.refresh_all()
        >
            {Refresh::BUTTON}
        </button>
    }
}

#[component]
fn ArrivalsRow(
    shelf: AppState,
    shown: Memo<Option<ArrivalsModel>>,
) -> impl IntoView {
    let row = move |model: ArrivalsModel| {
        let cards = model
            .cards
            .into_iter()
            .map(|card| view! { <BookCard card=card shelf=shelf /> })
            .collect_view();
        view! {
            <div class="arrivals">
                <div class="row-head">
                    <h3 class="row-title">{model.heading}</h3>
                    <button
                        class="arrivals-close"
                        type="button"
                        aria-label=Words::CLOSE_ARRIVALS
                        on:click=move |_| shelf.arrivals.set(Vec::new())
                    >
                        {Words::CLOSE}
                    </button>
                </div>
                <ul class="recent-row">{cards}</ul>
            </div>
        }
    };
    move || shown.get().map(row)
}

#[component]
fn RecentRow(
    shelf: AppState,
    recent: Memo<Vec<BookCardModel>>,
) -> impl IntoView {
    let card = move |card| view! { <BookCard card=card shelf=shelf /> };
    view! {
        <Show when=move || !recent.with(Vec::is_empty)>
            <div class="recent">
                <h3 class="row-title">{Words::RECENT_HEADING}</h3>
                <ul class="recent-row">
                    <For
                        each=move || recent.get()
                        key=Clone::clone
                        children=card
                    />
                </ul>
            </div>
            <h3 class="row-title">{Words::ALL_BOOKS_HEADING}</h3>
        </Show>
    }
}

#[component]
fn EmptyShelf(shelf: AppState, items: Items) -> impl IntoView {
    view! {
        <Show when=move || items.with(Vec::is_empty)>
            <div class="empty">
                <img
                    class="empty-icon"
                    src="icon.png"
                    alt=""
                    width="72"
                    height="72"
                />
                <p class="muted">
                    {move || empty_shelf_message(shelf.has_books())}
                </p>
            </div>
        </Show>
    }
}

#[component]
fn BookList(
    shelf: AppState,
    items: Items,
    opened: OpenedSeries,
) -> impl IntoView {
    let tile = move |item| match item {
        ShelfItemModel::Book(card) => {
            view! { <BookCard card=card shelf=shelf /> }.into_any()
        }
        ShelfItemModel::Bundle(series) => {
            let open = move |key| opened.open(key);
            view! { <BundleTile bundle=series shelf=shelf on_open=open /> }
                .into_any()
        }
    };
    view! {
        <ul class="shelf">
            <For each=move || items.get() key=Clone::clone children=tile />
        </ul>
    }
}
