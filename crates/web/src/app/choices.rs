use hondana_adapters::presenter::{
    ArrivalsModel, BookCardModel, ShelfItemModel, arrivals, choices_text,
    recent_row, remembered_choices, shelf_item_model, store_choice_in,
    store_filters,
};
use hondana_application::{view_groups_with_hand, view_shelf};
use hondana_domain::{
    Grouping, ShelfGroup, SortKey, Store, ViewQuery, with_missing_volumes,
};
use leptos::prelude::*;

use super::state::AppState;

#[derive(Clone, Copy)]
pub(super) struct Choices {
    pub(super) search: RwSignal<String>,
    pub(super) sort: RwSignal<SortKey>,
    pub(super) store: RwSignal<Option<Store>>,
    pub(super) grouping: RwSignal<Grouping>,
    pub(super) show_samples: RwSignal<bool>,
    pub(super) only_gaps: RwSignal<bool>,
    pub(super) picking: RwSignal<bool>,
}

impl Choices {
    pub(super) fn new(app: AppState) -> Self {
        let saved = app.remembered_view();
        let (grouping, sort) = remembered_choices(saved.as_deref());
        let choices = Self {
            search: RwSignal::new(String::new()),
            sort: RwSignal::new(sort),
            store: RwSignal::new(None),
            grouping: RwSignal::new(grouping),
            show_samples: RwSignal::new(false),
            only_gaps: RwSignal::new(false),
            picking: RwSignal::new(false),
        };
        choices.remember(app);
        choices
    }

    fn remember(self, app: AppState) {
        Effect::new(move |_| {
            let text = choices_text(self.grouping.get(), self.sort.get());
            app.remember_view(&text);
        });
    }

    fn query(self) -> ViewQuery {
        ViewQuery {
            sort: self.sort.get(),
            store: self.store.get(),
            search: self.search.get(),
            show_samples: self.show_samples.get(),
        }
    }

    pub(super) fn keep_store_in_sight(self, app: AppState) {
        Effect::new(move || {
            app.revision.track();
            let filters = store_filters(&app.library());
            let kept = store_choice_in(self.store.get(), &filters);
            if kept != self.store.get_untracked() {
                self.store.set(kept);
            }
        });
    }

    fn browsing(self) -> bool {
        self.search.with(|s| s.trim().is_empty()) && self.store.get().is_none()
    }

    fn groups(self, app: AppState) -> Vec<ShelfGroup> {
        app.revision.track();
        let query = self.query();
        let grouping = self.grouping.get();
        app.repo.with_value(|r| {
            view_groups_with_hand(r, &query, grouping).unwrap_or_default()
        })
    }

    pub(super) fn gaps(self, app: AppState) -> Memo<usize> {
        Memo::new(move |_| with_missing_volumes(self.groups(app)).len())
    }

    pub(super) fn items(self, app: AppState) -> Memo<Vec<ShelfItemModel>> {
        Memo::new(move |_| {
            let groups = self.groups(app);
            let shown = if self.only_gaps.get() {
                with_missing_volumes(groups)
            } else {
                groups
            };
            shown.iter().map(shelf_item_model).collect()
        })
    }

    pub(super) fn arrivals(self, app: AppState) -> Memo<Option<ArrivalsModel>> {
        Memo::new(move |_| {
            app.revision.track();
            let came = app.arrivals.get();
            if !self.browsing() || came.is_empty() {
                return None;
            }
            let entries = app.repo.with_value(|r| {
                view_shelf(r, &ViewQuery::default()).unwrap_or_default()
            });
            arrivals(&entries, &came)
        })
    }

    pub(super) fn recent(self, app: AppState) -> Memo<Vec<BookCardModel>> {
        Memo::new(move |_| {
            app.revision.track();
            if !self.browsing() {
                return Vec::new();
            }
            let entries = app.repo.with_value(|r| {
                view_shelf(r, &ViewQuery::default()).unwrap_or_default()
            });
            recent_row(&entries)
        })
    }
}
