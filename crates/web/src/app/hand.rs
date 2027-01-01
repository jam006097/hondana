use std::collections::BTreeSet;

use hondana_adapters::presenter::{
    BookCardModel, BundleModel, ShelfItemModel, Words, card_books,
    edit_grouping_label, join_choices, pick_label, split_name,
};
use hondana_domain::{HandGrouping, Placement, Store, StoreItemId};
use leptos::prelude::*;
use web_sys::HtmlSelectElement;

use super::state::AppState;

type Book = (Store, StoreItemId);
type Books = Vec<Book>;
type Picked = RwSignal<BTreeSet<Book>>;
type Items = Memo<Vec<ShelfItemModel>>;

#[derive(Clone, Copy)]
pub(super) struct HandPlace {
    pub(super) shelf: AppState,
    pub(super) items: Items,
    pub(super) key: RwSignal<Option<String>>,
    pub(super) editing: RwSignal<bool>,
}

impl HandPlace {
    fn stay_on(self, name: &str) {
        let key = self.items.with_untracked(|list| {
            list.iter().find_map(|item| match item {
                ShelfItemModel::Bundle(b) if b.name == name => {
                    Some(b.key.clone())
                }
                ShelfItemModel::Bundle(_) | ShelfItemModel::Book(_) => None,
            })
        });
        self.key.set(key);
    }

    fn place(self, books: Books, placement: Placement, name: &str) {
        if books.is_empty() {
            self.shelf
                .notice
                .set(hondana_adapters::presenter::Notice::guide(
                    Words::PICK_FIRST,
                ));
            return;
        }
        self.shelf.change_hand(
            move |hand, _| hand.place(books, &placement),
            Words::HAND_CHANGED,
        );
        self.stay_on(name);
    }

    fn take_out(self, books: Books, name: &str) {
        self.place(books, Placement::Alone, name);
    }

    fn split_off(self, books: Books, name: &str) {
        let new = self.items.with_untracked(|list| split_name(list, name));
        self.place(books, Placement::Into(new), name);
    }

    fn undo(self, name: String) {
        let kept = name.clone();
        self.shelf.change_hand(
            move |hand, entries| hand.undo(&name, entries),
            Words::HAND_UNDONE,
        );
        self.stay_on(&kept);
    }
}

pub(super) fn forget_all(hand: &mut HandGrouping) {
    *hand = HandGrouping::default();
}

fn flip_picks(set: &mut BTreeSet<Book>, books: &[Book], on: bool) {
    for book in books {
        if on {
            set.insert(book.clone());
        } else {
            set.remove(book);
        }
    }
}

fn pick_row(card: &BookCardModel, picked: Picked) -> impl IntoView + use<> {
    let title = card.title.clone();
    let books = card_books(card);
    let flip = move |on: bool| picked.update(|set| flip_picks(set, &books, on));
    view! {
        <li>
            <label>
                <input
                    class="pick"
                    type="checkbox"
                    aria-label=pick_label(&title)
                    on:change=move |e| flip(event_target_checked(&e))
                />
                <span>{title}</span>
            </label>
        </li>
    }
}

fn pick_list(
    series: StoredValue<BundleModel>,
    picked: Picked,
) -> impl IntoView {
    let rows = series.with_value(|s| {
        s.cards
            .iter()
            .map(|card| pick_row(card, picked))
            .collect_view()
    });
    view! { <ul class="picks">{rows}</ul> }
}

fn join_menu(
    place: HandPlace,
    series: StoredValue<BundleModel>,
) -> impl IntoView {
    let (key, name) = series.with_value(|s| (s.key.clone(), s.name.clone()));
    let choices = place.items.with_untracked(|list| join_choices(list, &key));
    let options = choices.iter().map(|choice| {
        let value = choice.value.clone();
        view! { <option value=value>{choice.label.clone()}</option> }
    });
    let options = options.collect_view();
    let choose = move |select: HtmlSelectElement| {
        let value = select.value();
        let books = choices
            .iter()
            .find(|choice| choice.value == value)
            .map_or_else(Vec::new, |choice| choice.books.clone());
        place.place(books, Placement::Into(name.clone()), &name);
    };
    view! {
        <select class="join-in" on:change=move |e| choose(event_target(&e))>
            <option value="" selected>{Words::JOIN_PROMPT}</option>
            {options}
        </select>
    }
}

fn edit_tools(
    place: HandPlace,
    series: StoredValue<BundleModel>,
) -> impl IntoView {
    let picked = RwSignal::new(BTreeSet::new());
    let chosen = move || picked.with_untracked(|p| p.iter().cloned().collect());
    let name = StoredValue::new(series.with_value(|s| s.name.clone()));
    let take_out = move |_| name.with_value(|n| place.take_out(chosen(), n));
    let split_off = move |_| name.with_value(|n| place.split_off(chosen(), n));
    view! {
        <div class="hand-edit">
            {pick_list(series, picked)}
            <div class="hand-actions">
                <button class="take-out" on:click=take_out>
                    {Words::TAKE_OUT}
                </button>
                <button class="split-off" on:click=split_off>
                    {Words::SPLIT_OFF}
                </button>
                {join_menu(place, series)}
            </div>
        </div>
    }
}

fn undo_button(place: HandPlace, name: String) -> impl IntoView {
    view! {
        <button class="undo-hand" on:click=move |_| place.undo(name.clone())>
            {Words::UNDO_HAND}
        </button>
    }
}

#[component]
pub(super) fn HandEditor(
    place: HandPlace,
    series: BundleModel,
) -> impl IntoView {
    let undo = series
        .by_hand
        .then(|| undo_button(place, series.name.clone()));
    let series = StoredValue::new(series);
    let editing = place.editing;
    view! {
        <div class="hand">
            <button
                class="edit-grouping"
                aria-pressed=move || editing.get().to_string()
                on:click=move |_| editing.update(|on| *on = !*on)
            >
                {move || edit_grouping_label(editing.get())}
            </button>
            {undo}
            {move || editing.get().then(|| edit_tools(place, series))}
        </div>
    }
}
