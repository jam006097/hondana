use hondana_adapters::presenter::{
    BookCardModel, BundleModel, LinkModel, NextReadModel, StoreCountModel,
};
use hondana_domain::Store;
use leptos::ev;
use leptos::prelude::*;

use super::state::AppState;

fn open_book(shelf: AppState, store: Store, page: String, book_id: String) {
    match store {
        Store::Kindle => shelf.open_kindle_book(page, book_id),
        Store::Kobo | Store::Honto => shelf.open_in_reader(store, book_id),
    }
}

#[component]
pub(super) fn StoreLink(
    shelf: AppState,
    link: LinkModel,
    class: &'static str,
    #[prop(optional)] spoken: Option<String>,
    children: Children,
) -> impl IntoView {
    let href = link.href.clone();
    let label = link.label.clone();
    let name = spoken.unwrap_or_else(|| label.clone());
    let open_in_app = move |event: ev::MouseEvent| {
        event.prevent_default();
        open_book(shelf, link.store, link.href.clone(), link.item_id.clone());
    };
    view! {
        <a
            class=class
            href=href
            title=label
            aria-label=name
            target="_blank"
            rel="noopener noreferrer"
            on:click=open_in_app
        >
            {children()}
        </a>
    }
}

fn cover_view(src: String) -> impl IntoView {
    view! {
        <img
            class="cover"
            src=src
            alt=""
            loading="lazy"
            decoding="async"
            referrerpolicy="no-referrer"
        />
    }
}

fn blank_cover(title: &str) -> impl IntoView {
    view! {
        <span class="cover cover-blank" aria-hidden="true">
            {title.to_owned()}
        </span>
    }
}

fn mark(class: &'static str, text: Option<String>) -> impl IntoView {
    text.map(|text| view! { <span class=class>{text}</span> })
}

pub(super) fn store_counts(stores: Vec<StoreCountModel>) -> impl IntoView {
    stores
        .into_iter()
        .map(|count| view! { <span class=count.css_class>{count.label}</span> })
        .collect_view()
}

fn picture(shelf: AppState, card: &BookCardModel) -> AnyView {
    let cover = match card.cover_src.clone() {
        Some(src) => cover_view(src).into_any(),
        None => blank_cover(&card.title).into_any(),
    };
    let picture = view! {
        {cover}
        {mark("progress", card.progress.clone())}
        {mark("sample-mark", card.sample_mark.map(str::to_owned))}
    };
    let spoken = card.spoken.clone();
    match card.links.first().cloned() {
        Some(link) => view! {
            <StoreLink shelf=shelf link=link class="open-cover" spoken=spoken>
                {picture}
            </StoreLink>
        }
        .into_any(),
        None => picture.into_any(),
    }
}

fn store_button(shelf: AppState, link: LinkModel) -> impl IntoView {
    let name = link.store_name;
    let class = link.css_class;
    view! {
        <StoreLink shelf=shelf link=link class=class>
            {name}
        </StoreLink>
    }
}

#[component]
pub(super) fn BookCard(card: BookCardModel, shelf: AppState) -> impl IntoView {
    let picture = picture(shelf, &card);
    let links = card
        .links
        .into_iter()
        .map(|link| store_button(shelf, link))
        .collect_view();
    view! {
        <li class="book">
            {picture}
            <p class="title" title=card.title.clone()>{card.title.clone()}</p>
            <p class="authors">{card.authors}</p>
            <div class="links">{links}</div>
        </li>
    }
}

fn stack(covers: Vec<String>, name: &str) -> AnyView {
    if covers.is_empty() {
        blank_cover(name).into_any()
    } else {
        covers.into_iter().map(cover_view).collect_view().into_any()
    }
}

pub(super) fn next_read(shelf: AppState, next: NextReadModel) -> impl IntoView {
    view! {
        <StoreLink
            shelf=shelf
            link=next.link
            class="bundle-next"
            spoken=next.spoken
        >
            {next.label}
        </StoreLink>
    }
}

#[component]
pub(super) fn BundleTile(
    bundle: BundleModel,
    shelf: AppState,
    on_open: impl Fn(String) + 'static,
) -> impl IntoView {
    let key = bundle.key;
    let next = bundle.next.map(|next| next_read(shelf, *next));
    let stack = stack(bundle.covers, &bundle.name);
    view! {
        <li class="bundle">
            <button
                class="bundle-open"
                aria-label=bundle.spoken
                on:click=move |_| on_open(key.clone())
            >
                <span class="stack">
                    {stack}
                    <span class="count-badge">{bundle.count_label}</span>
                </span>
                <span class="bundle-name">{bundle.name}</span>
                <span class="authors">{bundle.authors}</span>
                <span class="links store-counts">
                    {store_counts(bundle.stores)}
                </span>
                {mark("missing", bundle.missing)}
            </button>
            {next}
        </li>
    }
}
