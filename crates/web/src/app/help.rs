use hondana_adapters::presenter::{HelpTopic, Words};
use leptos::prelude::*;

use super::state::AppState;

#[component]
pub(super) fn Help(shelf: AppState, topic: HelpTopic) -> impl IntoView {
    let text = topic.help();
    let open = move || shelf.help.get() == Some(topic);
    view! {
        <span class="help">
            <button
                class=if topic.chip_label().is_some() { "help-button labeled" } else { "help-button" }
                type="button"
                data-help=topic.key()
                aria-label=topic.button_label()
                aria-expanded=move || if open() { "true" } else { "false" }
                on:click=move |_| shelf.toggle_help(topic)
            >
                {topic.chip_label().map(|label| view! { <span class="help-label">{label}</span> })}
                <span class="help-mark">"?"</span>
            </button>
            <Show when=open>
                <span class="help-bubble" role="note">
                    <strong class="help-title">{text.title}</strong>
                    <span class="help-body">{text.body}</span>
                    <button class="help-close" type="button" on:click=move |_| shelf.help.set(None)>{Words::CLOSE}</button>
                </span>
            </Show>
        </span>
    }
}
