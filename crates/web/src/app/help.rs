use hondana_adapters::presenter::{HelpTopic, Words};
use leptos::prelude::*;

use super::state::AppState;

fn chip(label: &'static str) -> impl IntoView {
    view! { <span class="help-label">{label}</span> }
}

fn button_class(topic: HelpTopic) -> &'static str {
    if topic.chip_label().is_some() {
        "help-button labeled"
    } else {
        "help-button"
    }
}

#[component]
pub(super) fn Help(shelf: AppState, topic: HelpTopic) -> impl IntoView {
    let open = move || shelf.help.get() == Some(topic);
    view! {
        <span class="help">
            <button
                class=button_class(topic)
                type="button"
                data-help=topic.key()
                aria-label=topic.button_label()
                aria-expanded=move || open().to_string()
                on:click=move |_| shelf.toggle_help(topic)
            >
                {topic.chip_label().map(chip)}
                <span class="help-mark">"?"</span>
            </button>
            <Show when=open>
                <HelpBubble shelf=shelf topic=topic />
            </Show>
        </span>
    }
}

#[component]
fn HelpBubble(shelf: AppState, topic: HelpTopic) -> impl IntoView {
    let text = topic.help();
    view! {
        <span class="help-bubble" role="note">
            <strong class="help-title">{text.title}</strong>
            <span class="help-body">{text.body}</span>
            <button
                class="help-close"
                type="button"
                on:click=move |_| shelf.help.set(None)
            >
                {Words::CLOSE}
            </button>
        </span>
    }
}
