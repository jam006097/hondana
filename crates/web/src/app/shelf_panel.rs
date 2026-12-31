use std::time::Duration;

use hondana_adapters::presenter::{
    BundleModel, GROUPING_CHOICES, HelpTopic, Refresh, SORT_CHOICES, ShelfItemModel, Words, counts_text,
    empty_shelf_message, find_bundle, grouping_from_value, recent_row, samples_toggle_label, shelf_item_model,
    shown_books, sort_from_value, store_filters,
};
use hondana_application::{view_groups, view_shelf};
use hondana_domain::{Grouping, SortKey, Store, ViewQuery};
use leptos::html;
use leptos::prelude::*;

use super::banners::OpeningNotice;
use super::cards::{BookCard, BundleTile};
use super::help::Help;
use super::state::AppState;

#[component]
pub(super) fn StoreFilter(shelf: AppState, chosen: RwSignal<Option<Store>>) -> impl IntoView {
    let chips = move || {
        shelf.revision.track();
        let library = shelf.library();
        store_filters(&library)
    };
    view! {
        <div class="segmented" role="group" aria-label=Words::STORE_FILTER_LABEL>
            <For
                each=chips
                key=|chip| (chip.value, chip.label.clone())
                children=move |chip| {
                    let store = chip.store;
                    let pressed = move || chosen.get() == store;
                    view! {
                        <button
                            class="store-chip"
                            type="button"
                            data-store=chip.value
                            aria-pressed=move || if pressed() { "true" } else { "false" }
                            on:click=move |_| chosen.set(store)
                        >
                            {chip.label}
                        </button>
                    }
                }
            />
        </div>
    }
}

#[component]
pub(super) fn ShelfPanel(shelf: AppState) -> impl IntoView {
    let search = RwSignal::new(String::new());
    let sort = RwSignal::new(SortKey::default());
    let store_filter = RwSignal::new(None::<Store>);

    let grouping = RwSignal::new(Grouping::default());
    let show_samples = RwSignal::new(false);

    let items = Memo::new(move |_| {
        shelf.revision.track();
        let query = ViewQuery {
            sort: sort.get(),
            store: store_filter.get(),
            search: search.get(),
            show_samples: show_samples.get(),
        };
        let groups = shelf
            .repo
            .with_value(|r| view_groups(r, &query, grouping.get()).unwrap_or_default());
        groups.iter().map(shelf_item_model).collect::<Vec<_>>()
    });
    let counts = Memo::new(move |_| shelf.revision.get());
    let recent = Memo::new(move |_| {
        shelf.revision.track();
        let browsing = search.with(|s| s.trim().is_empty()) && store_filter.get().is_none();
        if !browsing {
            return Vec::new();
        }
        let entries = shelf
            .repo
            .with_value(|r| view_shelf(r, &ViewQuery::default()).unwrap_or_default());
        recent_row(&entries)
    });

    let opened = RwSignal::new(None::<String>);
    let place = StoredValue::new(0.0_f64);
    let section = NodeRef::<html::Section>::new();
    let heading = NodeRef::<html::H3>::new();
    let bundle = Memo::new(move |_| {
        opened
            .get()
            .and_then(|key| items.with(|list| find_bundle(list, &key).cloned()))
    });
    let open_bundle = move |key: String| {
        place.set_value(window().scroll_y().unwrap_or_default());
        opened.set(Some(key));
        after_render(move || {
            if let Some(name) = heading.get_untracked() {
                let _focused = name.focus();
            }
            if let Some(panel) = section.get_untracked() {
                panel.scroll_into_view();
            }
        });
    };
    let go_back = move || {
        opened.set(None);
        after_render(move || window().scroll_to_with_x_and_y(0.0, place.get_value()));
    };

    view! {
        <section class="card shelf-panel" node_ref=section>
            <div class="browse" prop:hidden=move || bundle.with(Option::is_some)>
            <ShelfHeading shelf=shelf />
            <p class="counts muted">
                {move || {
                    counts.track();
                    counts_text(&shelf.library(), items.with(|list| shown_books(list)))
                }}
            </p>
            <Toolbar shelf=shelf search=search store_filter=store_filter grouping=grouping sort=sort show_samples=show_samples />
            <Show when=move || !recent.with(Vec::is_empty)>
                <div class="recent">
                    <h3 class="row-title">{Words::RECENT_HEADING}</h3>
                    <ul class="recent-row">
                        <For each=move || recent.get() key=Clone::clone children=move |card| view! { <BookCard card=card shelf=shelf /> } />
                    </ul>
                </div>
                <h3 class="row-title">{Words::ALL_BOOKS_HEADING}</h3>
            </Show>
            <Show when=move || items.with(Vec::is_empty)>
                <div class="empty">
                    <img class="empty-icon" src="icon.png" alt="" width="72" height="72" />
                    <p class="muted">{move || empty_shelf_message(shelf.has_books())}</p>
                </div>
            </Show>
            <ul class="shelf">
                <For
                    each=move || items.get()
                    key=Clone::clone
                    children=move |item| match item {
                        ShelfItemModel::Book(card) => view! { <BookCard card=card shelf=shelf /> }.into_any(),
                        ShelfItemModel::Bundle(series) => view! { <BundleTile bundle=series on_open=open_bundle /> }.into_any(),
                    }
                />
            </ul>
            </div>
            {move || bundle.get().map(|series| view! { <SeriesView series=series shelf=shelf heading=heading on_back=go_back /> })}
            <OpeningNotice shelf=shelf />
        </section>
    }
}

pub(super) fn after_render(work: impl FnOnce() + 'static) {
    set_timeout(work, Duration::ZERO);
}

#[component]
fn Toolbar(
    shelf: AppState,
    search: RwSignal<String>,
    store_filter: RwSignal<Option<Store>>,
    grouping: RwSignal<Grouping>,
    sort: RwSignal<SortKey>,
    show_samples: RwSignal<bool>,
) -> impl IntoView {
    let samples = move || {
        shelf.revision.track();
        samples_toggle_label(&shelf.library())
    };
    view! {
        <div class="toolbar">
            <div class="search-field">
                <svg class="search-icon" viewBox="0 0 20 20" aria-hidden="true">
                    <circle cx="8.5" cy="8.5" r="5.5" fill="none" stroke="currentColor" stroke-width="2" />
                    <line x1="12.6" y1="12.6" x2="17" y2="17" stroke="currentColor" stroke-width="2" stroke-linecap="round" />
                </svg>
                <input
                    type="search"
                    aria-label=Words::SEARCH_LABEL
                    placeholder=Words::SEARCH_LABEL
                    prop:value=move || search.get()
                    on:input=move |event| search.set(event_target_value(&event))
                />
            </div>
            <div class="toolbar-group">
                <StoreFilter shelf=shelf chosen=store_filter />
                <Help shelf=shelf topic=HelpTopic::StoreFilter />
            </div>
            <div class="toolbar-group">
                <span class="menu">
                    <select class="grouping" aria-label=Words::GROUPING_LABEL on:change=move |event| grouping.set(grouping_from_value(&event_target_value(&event)))>
                        {GROUPING_CHOICES.map(|(value, label)| view! { <option value=value>{label}</option> }).collect_view()}
                    </select>
                </span>
                <Help shelf=shelf topic=HelpTopic::Grouping />
                <span class="menu">
                    <select class="sort" aria-label=Words::SORT_LABEL on:change=move |event| sort.set(sort_from_value(&event_target_value(&event)))>
                        {SORT_CHOICES.map(|(value, label)| view! { <option value=value>{label}</option> }).collect_view()}
                    </select>
                </span>
            </div>
            {move || {
                samples()
                    .map(|label| {
                        view! {
                            <div class="toolbar-group">
                                <button
                                    class="samples-toggle"
                                    type="button"
                                    aria-pressed=move || if show_samples.get() { "true" } else { "false" }
                                    on:click=move |_| show_samples.update(|on| *on = !*on)
                                >
                                    {label}
                                </button>
                                <Help shelf=shelf topic=HelpTopic::Samples />
                            </div>
                        }
                    })
            }}
        </div>
    }
}

#[component]
fn SeriesView(
    series: BundleModel,
    shelf: AppState,
    heading: NodeRef<html::H3>,
    on_back: impl Fn() + 'static,
) -> impl IntoView {
    let cards = series
        .cards
        .into_iter()
        .map(|card| view! { <BookCard card=card shelf=shelf /> })
        .collect_view();
    let store_counts = series
        .stores
        .into_iter()
        .map(|count| view! { <span class=count.css_class>{count.label}</span> })
        .collect_view();
    view! {
        <div class="series">
            <button class="back" on:click=move |_| on_back()>{Words::BACK_TO_SHELF}</button>
            <h3 class="series-name" tabindex="-1" node_ref=heading>{series.name}</h3>
            <p class="series-summary muted">{series.summary}</p>
            <p class="links series-stores">{store_counts}</p>
            {series.missing.map(|text| view! { <p class="missing">{text}</p> })}
            <ul class="shelf">{cards}</ul>
        </div>
    }
}

#[component]
fn ShelfHeading(shelf: AppState) -> impl IntoView {
    view! {
        <div class="card-head">
            <h2>{Words::SHELF_HEADING}</h2>
            <Help shelf=shelf topic=HelpTopic::OpenBook />
            <span class="card-head-spacer"></span>
            <Show when=move || shelf.has_books()>
                <button class="refresh-list primary" prop:disabled=move || shelf.reading.get() on:click=move |_| shelf.refresh_all()>
                    {Refresh::BUTTON}
                </button>
            </Show>
        </div>
    }
}
