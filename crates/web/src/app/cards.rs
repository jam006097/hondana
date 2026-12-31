use hondana_adapters::presenter::{BookCardModel, BundleModel, LinkModel};
use hondana_domain::Store;
use leptos::ev;
use leptos::prelude::*;

use super::state::AppState;

#[component]
pub(super) fn StoreLink(shelf: AppState, link: LinkModel, class: &'static str, children: Children) -> impl IntoView {
    let LinkModel {
        label,
        href,
        store,
        item_id,
        ..
    } = link;
    let page = href.clone();
    let open_in_app = move |event: ev::MouseEvent| {
        event.prevent_default();
        match store {
            Store::Kindle => shelf.open_kindle_book(page.clone(), item_id.clone()),
            Store::Kobo | Store::Honto => shelf.open_in_reader(store, item_id.clone()),
        }
    };
    view! {
        <a class=class href=href title=label.clone() aria-label=label target="_blank" rel="noopener noreferrer" on:click=open_in_app>
            {children()}
        </a>
    }
}

pub(super) fn cover_view(src: String) -> impl IntoView {
    view! { <img class="cover" src=src alt="" loading="lazy" decoding="async" referrerpolicy="no-referrer" /> }
}

pub(super) fn cover_or_title(src: Option<String>, title: &str) -> AnyView {
    match src {
        Some(src) => cover_view(src).into_any(),
        None => view! { <span class="cover cover-blank" aria-hidden="true">{title.to_owned()}</span> }.into_any(),
    }
}

#[component]
pub(super) fn BookCard(card: BookCardModel, shelf: AppState) -> impl IntoView {
    let picture = view! {
        {cover_or_title(card.cover_src, &card.title)}
        {card.progress.map(|percent| view! { <span class="progress">{percent}</span> })}
        {card.sample_mark.map(|mark| view! { <span class="sample-mark">{mark}</span> })}
    };
    let cover = match card.links.first().cloned() {
        Some(link) => view! { <StoreLink shelf=shelf link=link class="open-cover">{picture}</StoreLink> }.into_any(),
        None => picture.into_any(),
    };
    let links = card
        .links
        .into_iter()
        .map(|link| {
            let name = link.store_name;
            let class = link.css_class;
            view! { <StoreLink shelf=shelf link=link class=class>{name}</StoreLink> }
        })
        .collect_view();
    view! {
        <li class="book">
            {cover}
            <p class="title" title=card.title.clone()>{card.title.clone()}</p>
            <p class="authors">{card.authors}</p>
            <div class="links">{links}</div>
        </li>
    }
}

#[component]
pub(super) fn BundleTile(bundle: BundleModel, on_open: impl Fn(String) + 'static) -> impl IntoView {
    let BundleModel {
        key,
        name,
        count_label,
        authors,
        covers,
        stores,
        missing,
        ..
    } = bundle;
    let store_counts = stores
        .into_iter()
        .map(|count| view! { <span class=count.css_class>{count.label}</span> })
        .collect_view();
    let stack = if covers.is_empty() {
        cover_or_title(None, &name)
    } else {
        covers.into_iter().map(cover_view).collect_view().into_any()
    };
    view! {
        <li class="bundle">
            <button class="bundle-open" on:click=move |_| on_open(key.clone())>
                <span class="stack">
                    {stack}
                    <span class="count-badge">{count_label}</span>
                </span>
                <span class="bundle-name">{name}</span>
                <span class="authors">{authors}</span>
                <span class="links store-counts">{store_counts}</span>
                {missing.map(|text| view! { <span class="missing">{text}</span> })}
            </button>
        </li>
    }
}
