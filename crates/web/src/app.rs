use std::time::Duration;

use hondana_adapters::desktop::store_code;
use hondana_adapters::presenter::{
    APP_NAME, BookCardModel, BundleModel, GROUPING_CHOICES, HelpTopic, LinkModel, NewBooks, Notice, PERSIST_LABEL,
    PRIVACY_LINE, REFRESH_HINT, SORT_CHOICES, ShelfItemModel, StoreWindow, TAGLINE, UpdateNotice, clear_button_label,
    counts_text, empty_shelf_message, find_bundle, grouping_from_value, import_message, recent_row, shelf_item_model,
    shown_books, sort_from_value, store_filters,
};
use hondana_adapters::{ImportError, ImportResult, parse_from_store};
use hondana_application::{clear_library, import_holdings, preview_import, view_groups, view_shelf};
use hondana_domain::{Grouping, Library, SortKey, Store, ViewQuery};
use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::desktop_bridge;
use crate::device_storage::BrowserRepository;
use hondana_application::LibraryRepository;

const KOBO_READER_WARM_UP_AFTER: Duration = Duration::from_secs(3);

#[derive(Clone, PartialEq, Eq)]
struct PendingBooks {
    question: String,
    found: ImportResult,
}

#[derive(Clone, Copy)]
struct AppState {
    repo: StoredValue<BrowserRepository, LocalStorage>,
    revision: RwSignal<u32>,
    notice: RwSignal<Notice>,
    reading: RwSignal<bool>,
    opening: RwSignal<Notice>,
    opening_busy: RwSignal<bool>,
    help: RwSignal<Option<HelpTopic>>,
    pending: RwSignal<Option<PendingBooks>>,
}

impl AppState {
    fn refresh(self) {
        self.revision.update(|n| *n = n.wrapping_add(1));
    }

    fn library(self) -> Library {
        self.repo.with_value(|r| r.load().unwrap_or_default())
    }

    fn has_books(self) -> bool {
        self.revision.track();
        let library = self.library();
        Store::ALL.into_iter().any(|store| library.count(store) > 0)
    }

    fn import(self, result: Result<ImportResult, ImportError>) -> Notice {
        let message = match result {
            Ok(imported) => {
                let store = imported.store;
                let skipped = imported.skipped;
                let saved = self
                    .repo
                    .try_update_value(|r| import_holdings(r, store, imported.holdings));
                match saved {
                    Some(Ok(count)) => Notice::info(import_message(store, count, skipped)),
                    Some(Err(error)) => Notice::error(error.to_string()),
                    None => Notice::error("取り込めませんでした"),
                }
            }
            Err(error) => Notice::error(error.to_string()),
        };
        self.refresh();
        message
    }

    fn apply(self, result: Result<ImportResult, ImportError>) {
        let message = self.import(result);
        self.notice.set(message);
    }

    fn apply_store_reply(self, store: Store, reply: Result<String, String>) {
        let message = match reply {
            Ok(payload) => self.import(parse_from_store(store, &payload)),
            Err(reason) => Notice::error(reason),
        };
        self.notice.set(message);
        self.reading.set(false);
    }

    fn open_store_window(self, store: Store) {
        spawn_local(async move {
            let message = match desktop_bridge::open_store_window(store_code(store)).await {
                Ok(()) => Notice::info(StoreWindow::opened_notice(store)),
                Err(reason) => Notice::error(reason),
            };
            self.notice.set(message);
        });
    }

    fn start_opening(self, store: Store) -> bool {
        if self.opening_busy.get_untracked() {
            return false;
        }
        self.opening_busy.set(true);
        self.opening.set(Notice::info(StoreWindow::opening_book(store)));
        true
    }

    fn finish_opening(self, reply: Result<(), String>) {
        self.opening
            .set(reply.err().map_or_else(Notice::default, Notice::error));
        self.opening_busy.set(false);
    }

    fn open_kobo_book(self, book_id: String) {
        if !self.start_opening(Store::Kobo) {
            return;
        }
        spawn_local(async move {
            self.finish_opening(desktop_bridge::open_kobo_book(&book_id).await);
        });
    }

    fn open_kindle_book(self, page: String) {
        if !self.start_opening(Store::Kindle) {
            return;
        }
        spawn_local(async move {
            if desktop_bridge::open_kindle_book(&page).await.is_err() {
                desktop_bridge::open_store_page(&page);
            }
            self.finish_opening(Ok(()));
        });
    }

    fn collect_from_store(self, store: Store) {
        if self.reading.get_untracked() {
            return;
        }
        self.reading.set(true);
        self.pending.set(None);
        self.notice.set(Notice::info(StoreWindow::collecting_notice(store)));
        spawn_local(async move {
            self.apply_store_reply(store, desktop_bridge::collect_from_store(store_code(store)).await);
        });
    }

    fn stores_on_shelf(self) -> Vec<Store> {
        let library = self.library();
        Store::ALL
            .into_iter()
            .filter(|store| library.count(*store) > 0)
            .collect()
    }

    fn look_for_new_books(self) {
        if self.reading.get_untracked() || self.pending.with_untracked(Option::is_some) {
            return;
        }
        let stores = self.stores_on_shelf();
        spawn_local(async move {
            for store in stores {
                let Ok(payload) = desktop_bridge::peek_store(store_code(store)).await else {
                    continue;
                };
                let Ok(found) = parse_from_store(store, &payload) else {
                    continue;
                };
                let change = self.repo.with_value(|r| preview_import(r, store, &found.holdings).ok());
                if let Some(change) = change.filter(|c| c.has_new_books())
                    && !self.reading.get_untracked()
                {
                    self.pending.set(Some(PendingBooks {
                        question: NewBooks::question(store, change),
                        found,
                    }));
                    return;
                }
            }
        });
    }

    fn accept_new_books(self) {
        if let Some(pending) = self.pending.get_untracked() {
            self.pending.set(None);
            self.apply(Ok(pending.found));
        }
    }

    fn toggle_help(self, topic: HelpTopic) {
        self.help
            .update(|open| *open = if *open == Some(topic) { None } else { Some(topic) });
    }
}

fn start_desktop_helpers(shelf: AppState) {
    set_timeout(
        move || {
            if shelf.stores_on_shelf().contains(&Store::Kobo) {
                spawn_local(desktop_bridge::prepare_kobo_reader());
            }
        },
        KOBO_READER_WARM_UP_AFTER,
    );
    set_timeout(move || shelf.look_for_new_books(), NewBooks::first_check_after());
    let _every = set_interval_with_handle(move || shelf.look_for_new_books(), NewBooks::check_every());
}

#[component]
pub fn App() -> impl IntoView {
    let shelf = AppState {
        repo: StoredValue::new_local(BrowserRepository::open()),
        revision: RwSignal::new(0),
        notice: RwSignal::new(Notice::default()),
        reading: RwSignal::new(false),
        opening: RwSignal::new(Notice::default()),
        opening_busy: RwSignal::new(false),
        help: RwSignal::new(None),
        pending: RwSignal::new(None),
    };
    let escape = window_event_listener(ev::keydown, move |event| {
        if event.key() == "Escape" {
            shelf.help.set(None);
        }
    });
    on_cleanup(move || escape.remove());
    start_desktop_helpers(shelf);

    view! {
        <header class="site-header">
            <div class="brand">
                <img class="brand-icon" src="icon.png" alt="" width="36" height="36" />
                <div>
                    <h1>{APP_NAME}</h1>
                    <p class="lead">{TAGLINE}</p>
                </div>
            </div>
            <Help shelf=shelf topic=HelpTopic::Privacy />
        </header>
        <main>
            <UpdateBanner shelf=shelf />
            <NewBooksBanner shelf=shelf />
            <ImportPanel shelf=shelf />
            <ShelfPanel shelf=shelf />
            <SettingsPanel shelf=shelf />
        </main>
        <footer class="site-footer">
            <p>{PRIVACY_LINE}</p>
            <p>"KindleはAmazon.com, Inc.またはその関連会社の商標です。楽天Koboは楽天グループ株式会社の商標です。このアプリは各社と関係ありません。"</p>
            <p><a class="licenses" href="licenses.html">"使っているオープンソースのライセンス"</a></p>
        </footer>
    }
}

#[component]
fn Help(shelf: AppState, topic: HelpTopic) -> impl IntoView {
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
                    <button class="help-close" type="button" on:click=move |_| shelf.help.set(None)>"閉じる"</button>
                </span>
            </Show>
        </span>
    }
}

#[component]
fn UpdateBanner(shelf: AppState) -> impl IntoView {
    let available = RwSignal::new(None::<String>);
    let installing = RwSignal::new(false);
    spawn_local(async move { available.set(desktop_bridge::check_for_update().await) });
    let install = move |_| {
        installing.set(true);
        shelf.notice.set(Notice::info(UpdateNotice::INSTALLING));
        spawn_local(async move {
            if let Err(reason) = desktop_bridge::install_update().await {
                shelf.notice.set(Notice::error(reason));
                installing.set(false);
            }
        });
    };
    move || {
        available.get().map(|version| {
            view! {
                <section class="banner update" role="status">
                    <p>{UpdateNotice::available(&version)}</p>
                    <button class="install-update primary" prop:disabled=move || installing.get() on:click=install>
                        {UpdateNotice::BUTTON}
                    </button>
                </section>
            }
        })
    }
}

#[component]
fn NewBooksBanner(shelf: AppState) -> impl IntoView {
    move || {
        shelf.pending.get().map(|pending| {
            view! {
                <section class="banner new-books" role="status">
                    <p>{pending.question}</p>
                    <div class="banner-actions">
                        <button class="decline-new secondary" on:click=move |_| shelf.pending.set(None)>{NewBooks::DECLINE}</button>
                        <button class="accept-new primary" on:click=move |_| shelf.accept_new_books()>{NewBooks::ACCEPT}</button>
                    </div>
                </section>
            }
        })
    }
}

#[component]
fn ImportPanel(shelf: AppState) -> impl IntoView {
    let store_tiles = Store::ALL
        .into_iter()
        .map(|store| {
            view! {
                <div class="store-tile" data-store=store_code(store)>
                    <div class="store-meta">
                        <span class="store-name"><span class="dot" data-store=store_code(store)></span>{store.label()}</span>
                        <button class="store-login secondary" data-store=store_code(store) on:click=move |_| shelf.open_store_window(store)>
                            {StoreWindow::login_label(store)}
                        </button>
                    </div>
                    <button
                        class="store-collect primary"
                        data-store=store_code(store)
                        prop:disabled=move || shelf.reading.get()
                        on:click=move |_| shelf.collect_from_store(store)
                    >
                        {StoreWindow::collect_label(store)}
                    </button>
                </div>
            }
        })
        .collect_view();
    let fold_open = move || !shelf.has_books();

    view! {
        <section class="card import">
            <div class="card-head">
                <h2>"本棚を読み込む"</h2>
                <Help shelf=shelf topic=HelpTopic::Import />
                <span class="card-head-spacer"></span>
                <Help shelf=shelf topic=HelpTopic::Login />
            </div>
            <div class="store-tiles">{store_tiles}</div>
            <details class="how-to" prop:open=fold_open>
                <summary>"使い方"</summary>
                <p>"「読み込む」で各ストアの本棚を読み込みます。初めてのときやログインが切れたときは、開いた窓でストアの公式ページにご自分でログインしてください。ログイン状態は普通のブラウザと同じくこのパソコンの中だけに残ります。入力した内容をこのアプリが見たり保存したりすることはありません。"</p>
            </details>
            <p class="refresh-hint">{REFRESH_HINT}</p>
            <p class=move || shelf.notice.with(Notice::css_class) role="status">
                {move || shelf.notice.with(|n| n.text().to_owned())}
            </p>
        </section>
    }
}

#[component]
fn SettingsPanel(shelf: AppState) -> impl IntoView {
    let persist = RwSignal::new(shelf.repo.with_value(BrowserRepository::persists));
    let toggle_persist = move |event: ev::Event| {
        let on = event_target_checked(&event);
        let result = shelf.repo.try_update_value(|r| r.set_persist(on));
        match result {
            Some(Ok(())) => {
                persist.set(on);
                shelf.notice.set(Notice::info(if on {
                    "この端末に保存します"
                } else {
                    "この端末の保存データを消しました"
                }));
            }
            Some(Err(error)) => shelf.notice.set(Notice::error(error.to_string())),
            None => shelf.notice.set(Notice::error("設定を変えられませんでした")),
        }
    };

    let clear_armed = RwSignal::new(false);
    let clear_all = move |_| {
        if !clear_armed.get_untracked() {
            clear_armed.set(true);
            return;
        }
        clear_armed.set(false);
        let result = shelf.repo.try_update_value(clear_library);
        shelf.notice.set(match result {
            Some(Ok(())) => Notice::info("本棚を空にしました"),
            Some(Err(error)) => Notice::error(error.to_string()),
            None => Notice::error("消せませんでした"),
        });
        shelf.pending.set(None);
        shelf.refresh();
    };

    view! {
        <section class="card settings">
            <h2>"設定"</h2>
            <div class="setting-row">
                <label class="switch-label">
                    <input class="persist switch" type="checkbox" role="switch" prop:checked=move || persist.get() on:change=toggle_persist />
                    <span>{PERSIST_LABEL}</span>
                </label>
                <Help shelf=shelf topic=HelpTopic::Saving />
            </div>
            <div class="setting-row">
                <button class="danger" on:click=clear_all>{move || clear_button_label(clear_armed.get())}</button>
                <Help shelf=shelf topic=HelpTopic::Clear />
            </div>
        </section>
    }
}

#[component]
fn StoreFilter(shelf: AppState, chosen: RwSignal<Option<Store>>) -> impl IntoView {
    let chips = move || {
        shelf.revision.track();
        let library = shelf.library();
        store_filters(&library)
    };
    view! {
        <div class="segmented" role="group" aria-label="ストアで絞り込む">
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
fn ShelfPanel(shelf: AppState) -> impl IntoView {
    let search = RwSignal::new(String::new());
    let sort = RwSignal::new(SortKey::default());
    let store_filter = RwSignal::new(None::<Store>);

    let grouping = RwSignal::new(Grouping::default());

    let items = Memo::new(move |_| {
        shelf.revision.track();
        let query = ViewQuery {
            sort: sort.get(),
            store: store_filter.get(),
            search: search.get(),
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
    let go_back = move |_| {
        opened.set(None);
        after_render(move || window().scroll_to_with_x_and_y(0.0, place.get_value()));
    };

    view! {
        <section class="card shelf-panel" node_ref=section>
            <div class="browse" prop:hidden=move || bundle.with(Option::is_some)>
            <div class="card-head">
                <h2>"本棚"</h2>
                <Help shelf=shelf topic=HelpTopic::OpenBook />
            </div>
            <p class="counts muted">
                {move || {
                    counts.track();
                    counts_text(&shelf.library(), items.with(|list| shown_books(list)))
                }}
            </p>
            <div class="toolbar">
                <div class="search-field">
                    <svg class="search-icon" viewBox="0 0 20 20" aria-hidden="true">
                        <circle cx="8.5" cy="8.5" r="5.5" fill="none" stroke="currentColor" stroke-width="2" />
                        <line x1="12.6" y1="12.6" x2="17" y2="17" stroke="currentColor" stroke-width="2" stroke-linecap="round" />
                    </svg>
                    <input
                        type="search"
                        aria-label="書名・著者で探す"
                        placeholder="書名・著者で探す"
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
                        <select class="grouping" aria-label="まとめ方" on:change=move |event| grouping.set(grouping_from_value(&event_target_value(&event)))>
                            {GROUPING_CHOICES.map(|(value, label)| view! { <option value=value>{label}</option> }).collect_view()}
                        </select>
                    </span>
                    <Help shelf=shelf topic=HelpTopic::Grouping />
                    <span class="menu">
                        <select class="sort" aria-label="並べ替え" on:change=move |event| sort.set(sort_from_value(&event_target_value(&event)))>
                            {SORT_CHOICES.map(|(value, label)| view! { <option value=value>{label}</option> }).collect_view()}
                        </select>
                    </span>
                </div>
            </div>
            <Show when=move || !recent.with(Vec::is_empty)>
                <div class="recent">
                    <h3 class="row-title">"最近開いた本"</h3>
                    <ul class="recent-row">
                        <For each=move || recent.get() key=Clone::clone children=move |card| view! { <BookCard card=card shelf=shelf /> } />
                    </ul>
                </div>
                <h3 class="row-title">"すべての本"</h3>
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
            {move || {
                bundle.get().map(|series| {
                    let cards = series.cards.into_iter().map(|card| view! { <BookCard card=card shelf=shelf /> }).collect_view();
                    let store_counts = series
                        .stores
                        .into_iter()
                        .map(|count| view! { <span class=count.css_class>{count.label}</span> })
                        .collect_view();
                    view! {
                        <div class="series">
                            <button class="back" on:click=go_back>"‹ 本棚に戻る"</button>
                            <h3 class="series-name" tabindex="-1" node_ref=heading>{series.name}</h3>
                            <p class="series-summary muted">{series.summary}</p>
                            <p class="links series-stores">{store_counts}</p>
                            {series.missing.map(|text| view! { <p class="missing">{text}</p> })}
                            <ul class="shelf">{cards}</ul>
                        </div>
                    }
                })
            }}
            <OpeningNotice shelf=shelf />
        </section>
    }
}

fn after_render(work: impl FnOnce() + 'static) {
    set_timeout(work, Duration::ZERO);
}

#[component]
fn OpeningNotice(shelf: AppState) -> impl IntoView {
    move || {
        let notice = shelf.opening.get();
        (!notice.is_empty()).then(|| {
            let waiting = !notice.is_error();
            view! {
                <div class=("notice-error", notice.is_error()) class="opening" role="status">
                    {waiting.then(|| view! { <span class="spinner" aria-hidden="true"></span> })}
                    <span class="opening-text">{notice.text().to_owned()}</span>
                    <button aria-label="閉じる" on:click=move |_| shelf.opening.set(Notice::default())>"✕"</button>
                </div>
            }
        })
    }
}

#[component]
fn StoreLink(shelf: AppState, link: LinkModel, class: &'static str, children: Children) -> impl IntoView {
    let LinkModel {
        label, href, kobo_book, ..
    } = link;
    let page = href.clone();
    let open_in_app = move |event: ev::MouseEvent| {
        event.prevent_default();
        match kobo_book.clone() {
            Some(book_id) => shelf.open_kobo_book(book_id),
            None => shelf.open_kindle_book(page.clone()),
        }
    };
    view! {
        <a class=class href=href title=label.clone() aria-label=label target="_blank" rel="noopener noreferrer" on:click=open_in_app>
            {children()}
        </a>
    }
}

fn cover_view(src: String) -> impl IntoView {
    view! { <img class="cover" src=src alt="" loading="lazy" decoding="async" referrerpolicy="no-referrer" /> }
}

fn cover_or_title(src: Option<String>, title: &str) -> AnyView {
    match src {
        Some(src) => cover_view(src).into_any(),
        None => view! { <span class="cover cover-blank" aria-hidden="true">{title.to_owned()}</span> }.into_any(),
    }
}

#[component]
fn BookCard(card: BookCardModel, shelf: AppState) -> impl IntoView {
    let picture = view! {
        {cover_or_title(card.cover_src, &card.title)}
        {card.progress.map(|percent| view! { <span class="progress">{percent}</span> })}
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
fn BundleTile(bundle: BundleModel, on_open: impl Fn(String) + 'static) -> impl IntoView {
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
