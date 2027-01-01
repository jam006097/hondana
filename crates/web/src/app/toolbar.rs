use hondana_adapters::presenter::{
    GROUPING_CHOICES, HelpTopic, SORT_CHOICES, StoreFilterModel, Words,
    grouping_from_value, grouping_value, samples_toggle_label, sort_from_value,
    sort_value, store_filters,
};
use hondana_domain::Store;
use leptos::ev;
use leptos::prelude::*;

use super::choices::Choices;
use super::help::Help;
use super::state::AppState;

#[component]
pub(super) fn Toolbar(shelf: AppState, choices: Choices) -> impl IntoView {
    view! {
        <div class="toolbar">
            <SearchField search=choices.search />
            <div class="toolbar-group">
                <StoreFilter shelf=shelf chosen=choices.store />
                <Help shelf=shelf topic=HelpTopic::STORE_FILTER />
            </div>
            <div class="toolbar-group">
                <GroupingMenu choices=choices />
                <Help shelf=shelf topic=HelpTopic::GROUPING />
                <SortMenu choices=choices />
            </div>
            <SamplesToggle shelf=shelf shown=choices.show_samples />
        </div>
    }
}

#[component]
fn SearchIcon() -> impl IntoView {
    view! {
        <svg class="search-icon" viewBox="0 0 20 20" aria-hidden="true">
            <g fill="none" stroke="currentColor" stroke-width="2">
                <circle cx="8.5" cy="8.5" r="5.5" />
                <line
                    x1="12.6"
                    y1="12.6"
                    x2="17"
                    y2="17"
                    stroke-linecap="round"
                />
            </g>
        </svg>
    }
}

#[component]
fn SearchField(search: RwSignal<String>) -> impl IntoView {
    view! {
        <div class="search-field">
            <SearchIcon />
            <input
                type="search"
                aria-label=Words::SEARCH_LABEL
                placeholder=Words::SEARCH_LABEL
                prop:value=move || search.get()
                on:input=move |event| search.set(event_target_value(&event))
            />
        </div>
    }
}

#[component]
fn StoreFilter(
    shelf: AppState,
    chosen: RwSignal<Option<Store>>,
) -> impl IntoView {
    let filters = move || {
        shelf.revision.track();
        store_filters(&shelf.library())
    };
    let chip = move |filter| {
        view! { <StoreChip filter=filter chosen=chosen /> }
    };
    view! {
        <div
            class="segmented"
            role="group"
            aria-label=Words::STORE_FILTER_LABEL
        >
            <For
                each=filters
                key=|filter| (filter.value, filter.label.clone())
                children=chip
            />
        </div>
    }
}

#[component]
fn StoreChip(
    filter: StoreFilterModel,
    chosen: RwSignal<Option<Store>>,
) -> impl IntoView {
    let store = filter.store;
    view! {
        <button
            class="store-chip"
            type="button"
            data-store=filter.value
            aria-pressed=move || (chosen.get() == store).to_string()
            on:click=move |_| chosen.set(store)
        >
            {filter.label}
        </button>
    }
}

fn options<const N: usize>(
    choices: [(&'static str, &'static str); N],
) -> impl IntoView {
    choices
        .map(|(value, label)| view! { <option value=value>{label}</option> })
        .collect_view()
}

#[component]
fn GroupingMenu(choices: Choices) -> impl IntoView {
    let choose = move |event: ev::Event| {
        let value = event_target_value(&event);
        choices.grouping.set(grouping_from_value(&value));
    };
    view! {
        <span class="menu">
            <select
                class="grouping"
                aria-label=Words::GROUPING_LABEL
                prop:value=move || grouping_value(choices.grouping.get())
                on:change=choose
            >
                {options(GROUPING_CHOICES)}
            </select>
        </span>
    }
}

#[component]
fn SortMenu(choices: Choices) -> impl IntoView {
    let choose = move |event: ev::Event| {
        let value = event_target_value(&event);
        choices.sort.set(sort_from_value(&value));
    };
    view! {
        <span class="menu">
            <select
                class="sort"
                aria-label=Words::SORT_LABEL
                prop:value=move || sort_value(choices.sort.get())
                on:change=choose
            >
                {options(SORT_CHOICES)}
            </select>
        </span>
    }
}

#[component]
fn SamplesToggle(shelf: AppState, shown: RwSignal<bool>) -> impl IntoView {
    let toggle = move |label: String| {
        view! {
            <div class="toolbar-group">
                <button
                    class="samples-toggle"
                    type="button"
                    aria-pressed=move || shown.get().to_string()
                    on:click=move |_| shown.update(|on| *on = !*on)
                >
                    {label}
                </button>
                <Help shelf=shelf topic=HelpTopic::SAMPLES />
            </div>
        }
    };
    move || {
        shelf.revision.track();
        samples_toggle_label(&shelf.library()).map(toggle)
    }
}
