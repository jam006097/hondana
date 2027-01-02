use std::time::Duration;

use hondana_adapters::presenter::{Notice, Words};
use leptos::prelude::*;

use super::state::AppState;

const GOOD_NEWS_STAYS_FOR: Duration = Duration::from_secs(8);

fn fade_good_news(notice: RwSignal<Notice>) {
    let shown = StoredValue::new(0_u32);
    Effect::new(move |_| {
        let fades = notice.with(Notice::fades);
        shown.update_value(|count| *count = count.wrapping_add(1));
        let this = shown.get_value();
        if fades {
            let hide = move || {
                if shown.get_value() == this {
                    notice.set(Notice::default());
                }
            };
            set_timeout(hide, GOOD_NEWS_STAYS_FOR);
        }
    });
}

#[component]
pub(super) fn Toasts(shelf: AppState) -> impl IntoView {
    fade_good_news(shelf.notice);
    view! {
        <div class="toasts" role="status">
            <Toast notice=shelf.notice kind="toast" />
            <Toast notice=shelf.opening kind="toast opening" />
        </div>
    }
}

fn sign(notice: &Notice) -> AnyView {
    if notice.is_progress() {
        view! { <span class="spinner" aria-hidden="true"></span> }.into_any()
    } else {
        let mark = notice.mark();
        view! { <span class="toast-mark" aria-hidden="true">{mark}</span> }
            .into_any()
    }
}

#[component]
fn Toast(notice: RwSignal<Notice>, kind: &'static str) -> impl IntoView {
    let shown = move |told: Notice| {
        view! {
            <div class=kind class=("failed", told.is_error())>
                {sign(&told)}
                <span class=told.css_class()>{told.text().to_owned()}</span>
                <button
                    type="button"
                    aria-label=Words::CLOSE
                    on:click=move |_| notice.set(Notice::default())
                >
                    {Words::CLOSE_MARK}
                </button>
            </div>
        }
    };
    move || {
        let told = notice.get();
        (!told.is_empty()).then(|| shown(told))
    }
}
