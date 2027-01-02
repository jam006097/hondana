use std::time::Duration;

use hondana_adapters::presenter::{
    BundleModel, ShelfItemModel, Words, find_bundle,
};
use leptos::html;
use leptos::prelude::*;

use super::cards::{BookCard, next_read, store_counts};
use super::hand::{HandEditor, HandPlace};
use super::state::AppState;

fn after_render(work: impl FnOnce() + 'static) {
    set_timeout(work, Duration::ZERO);
}

#[derive(Clone, Copy)]
pub(super) struct OpenedSeries {
    key: RwSignal<Option<String>>,
    editing: RwSignal<bool>,
    place: StoredValue<f64>,
    heading: NodeRef<html::H3>,
    pub(super) section: NodeRef<html::Section>,
}

impl OpenedSeries {
    pub(super) fn new() -> Self {
        Self {
            key: RwSignal::new(None),
            editing: RwSignal::new(false),
            place: StoredValue::new(0.0),
            heading: NodeRef::new(),
            section: NodeRef::new(),
        }
    }

    pub(super) fn among(
        self,
        items: Memo<Vec<ShelfItemModel>>,
    ) -> Memo<Option<BundleModel>> {
        Memo::new(move |_| {
            self.key.get().and_then(|key| {
                items.with(|list| find_bundle(list, &key).cloned())
            })
        })
    }

    pub(super) fn open(self, key: String) {
        self.place
            .set_value(window().scroll_y().unwrap_or_default());
        self.editing.set(false);
        self.key.set(Some(key));
        after_render(move || {
            if let Some(name) = self.heading.get_untracked() {
                let _focused = name.focus();
            }
            if let Some(panel) = self.section.get_untracked() {
                panel.scroll_into_view();
            }
        });
    }

    fn hand_place(
        self,
        app: AppState,
        items: Memo<Vec<ShelfItemModel>>,
    ) -> HandPlace {
        HandPlace {
            shelf: app,
            items,
            key: self.key,
            editing: self.editing,
        }
    }

    pub(super) fn is_open(self) -> bool {
        self.key.with_untracked(Option::is_some)
    }

    pub(super) fn forget(self) {
        self.editing.set(false);
        self.key.set(None);
    }

    pub(super) fn close(self) {
        self.forget();
        after_render(move || {
            window().scroll_to_with_x_and_y(0.0, self.place.get_value());
        });
    }
}

fn series_actions(
    series: BundleModel,
    shelf: AppState,
    place: HandPlace,
) -> impl IntoView {
    let next = series.next.clone().map(|next| next_read(shelf, *next));
    view! {
        <div class="series-actions">
            {next}
            <HandEditor place=place series=series />
        </div>
    }
}

#[component]
pub(super) fn SeriesView(
    series: BundleModel,
    shelf: AppState,
    opened: OpenedSeries,
    items: Memo<Vec<ShelfItemModel>>,
) -> impl IntoView {
    let actions =
        series_actions(series.clone(), shelf, opened.hand_place(shelf, items));
    let cards = series
        .cards
        .into_iter()
        .map(|card| view! { <BookCard card=card shelf=shelf /> })
        .collect_view();
    view! {
        <div class="series">
            <button class="back" on:click=move |_| opened.close()>
                {Words::BACK_TO_SHELF}
            </button>
            <h3 class="series-name" tabindex="-1" node_ref=opened.heading>
                {series.name}
            </h3>
            <p class="series-summary muted">{series.summary}</p>
            <p class="links series-stores">{store_counts(series.stores)}</p>
            {series.missing.map(|text| view! { <p class="missing">{text}</p> })}
            {actions}
            <ul class="shelf">{cards}</ul>
        </div>
    }
}
