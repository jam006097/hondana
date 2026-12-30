use hondana_adapters::desktop::store_code;
use hondana_adapters::presenter::{
    BookCardModel, Bookmarklet, LinkModel, Notice, StoreWindow, UpdateNotice, card_model, clear_button_label,
    counts_text, empty_shelf_message, import_message, persist_label, privacy_line, sort_from_value, store_from_value,
};
use hondana_adapters::{ImportError, ImportResult, parse_from_store, parse_import, parse_message};
use hondana_application::{clear_library, import_holdings, view_shelf};
use hondana_domain::{Library, SortKey, Store, ViewQuery};
use leptos::ev;
use leptos::prelude::*;
use leptos::task::spawn_local;
use web_sys::HtmlInputElement;

use crate::bookmarklet;
use crate::desktop_bridge;
use crate::device_storage::BrowserRepository;
use hondana_application::LibraryRepository;

#[derive(Clone, Copy)]
struct AppState {
    repo: StoredValue<BrowserRepository, LocalStorage>,
    revision: RwSignal<u32>,
    notice: RwSignal<Notice>,
    reading: RwSignal<bool>,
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

    fn collect_from_store(self, store: Store) {
        if self.reading.get_untracked() {
            return;
        }
        self.reading.set(true);
        self.notice.set(Notice::info(StoreWindow::collecting_notice(store)));
        spawn_local(async move {
            self.apply_store_reply(store, desktop_bridge::collect_from_store(store_code(store)).await);
        });
    }
}

fn app_origin() -> String {
    window().location().origin().unwrap_or_default()
}

fn is_import_mode() -> bool {
    window().location().hash().is_ok_and(|h| h == "#import")
}

#[component]
pub fn App() -> impl IntoView {
    let shelf = AppState {
        repo: StoredValue::new_local(BrowserRepository::open()),
        revision: RwSignal::new(0),
        notice: RwSignal::new(if is_import_mode() {
            Notice::info("ストアのページから一覧が届くのを待っています…")
        } else {
            Notice::default()
        }),
        reading: RwSignal::new(false),
    };
    let last_message = StoredValue::new_local((String::new(), String::new()));
    let handle = window_event_listener(ev::message, move |event| {
        let Some(text) = event.data().as_string() else { return };
        let received = (event.origin(), text);
        if last_message.with_value(|last| *last == received) {
            return;
        }
        last_message.set_value(received.clone());
        let (origin, payload) = received;
        shelf.apply(parse_message(&origin, &payload));
    });
    on_cleanup(move || handle.remove());

    view! {
        <header class="site-header">
            <h1>"まとめ本棚"</h1>
            <p class="lead">"KindleとKoboの本を1か所に並べます。読むときは各ストアのアプリやリーダーで開きます。"</p>
        </header>
        <main>
            <UpdateBanner shelf=shelf />
            <ImportPanel shelf=shelf />
            <ShelfPanel shelf=shelf />
        </main>
        <footer class="site-footer">
            <p>{privacy_line(desktop_bridge::is_desktop())}</p>
            <p>"KindleはAmazon.com, Inc.またはその関連会社の商標です。楽天Koboは楽天グループ株式会社の商標です。このアプリは各社と関係ありません。"</p>
        </footer>
    }
}

#[component]
fn UpdateBanner(shelf: AppState) -> impl IntoView {
    let available = RwSignal::new(None::<String>);
    let installing = RwSignal::new(false);
    if desktop_bridge::is_desktop() {
        spawn_local(async move { available.set(desktop_bridge::check_for_update().await) });
    }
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
                <section class="update" role="status">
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
fn ImportPanel(shelf: AppState) -> impl IntoView {
    let pasted = RwSignal::new(String::new());
    let persist = RwSignal::new(shelf.repo.with_value(BrowserRepository::persists));
    let origin = app_origin();
    let bookmarklets = Bookmarklet::ALL
        .into_iter()
        .map(|kind| view! { <a class="bookmarklet" href=bookmarklet::href(kind, &origin)>{kind.label()}</a> " " })
        .collect_view();
    let store_rows = Store::ALL
        .into_iter()
        .map(|store| {
            view! {
                <div class="store-row">
                    <button
                        class="store-collect primary"
                        data-store=store_code(store)
                        prop:disabled=move || shelf.reading.get()
                        on:click=move |_| shelf.collect_from_store(store)
                    >
                        {StoreWindow::collect_label(store)}
                    </button>
                    " "
                    <button class="store-login secondary" data-store=store_code(store) on:click=move |_| shelf.open_store_window(store)>
                        {StoreWindow::login_label(store)}
                    </button>
                </div>
            }
        })
        .collect_view();
    let fold_open = move || !shelf.has_books();
    let source_steps = if desktop_bridge::is_desktop() {
        view! {
            {store_rows}
            <details class="how-to" prop:open=fold_open>
                <summary>"使い方"</summary>
                <p>"「読み込む」で各ストアの本棚を読み込みます。初めてのときやログインが切れたときは、開いた窓でストアの公式ページにご自分でログインしてください。ログイン状態は普通のブラウザと同じくこのパソコンの中だけに残ります。入力した内容をこのアプリが見たり保存したりすることはありません。"</p>
            </details>
        }
        .into_any()
    } else {
        view! {
            <details class="how-to" prop:open=fold_open>
                <summary>"取り込み方"</summary>
                <ol class="steps">
                <li>
                    "使うストアのボタンを、ブックマークバーへドラッグして登録します: "
                    {bookmarklets}
                </li>
                <li>"Kindleの本棚ページ（read.amazon.co.jp）か、楽天Koboのライブラリページにいつも通りログインして開きます。"</li>
                <li>"登録したブックマークを押すと、このアプリのタブに一覧が届きます。"</li>
                </ol>
            </details>
        }
        .into_any()
    };

    let import_pasted = move |_| {
        let text = pasted.get_untracked();
        shelf.apply(parse_import(&text));
        pasted.set(String::new());
    };

    let import_file = move |event: ev::Event| {
        let input: HtmlInputElement = event_target(&event);
        let Some(file) = input.files().and_then(|files| files.get(0)) else {
            return;
        };
        spawn_local(async move {
            let text = wasm_bindgen_futures::JsFuture::from(file.text())
                .await
                .ok()
                .and_then(|v| v.as_string());
            match text {
                Some(json) => shelf.apply(parse_import(&json)),
                None => shelf.notice.set(Notice::error("ファイルを読めませんでした")),
            }
        });
    };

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
        shelf.refresh();
    };

    view! {
        <section class="panel">
            <h2>"取り込む"</h2>
            {source_steps}
            <details>
                <summary>"一覧を貼り付けて取り込む"</summary>
                <textarea
                    rows="4"
                    placeholder="ブックマークレットがコピーした一覧を貼り付け"
                    prop:value=move || pasted.get()
                    on:input=move |event| pasted.set(event_target_value(&event))
                ></textarea>
                <button class="paste-import" on:click=import_pasted>"貼り付けて取り込む"</button>
                <label class="file">"ファイルから取り込む " <input type="file" accept="application/json,.json" on:change=import_file /></label>
            </details>
            <div class="row">
                <label>
                    <input class="persist" type="checkbox" prop:checked=move || persist.get() on:change=toggle_persist />
                    {persist_label(desktop_bridge::is_desktop())}
                </label>
                <button class="danger" on:click=clear_all>{move || clear_button_label(clear_armed.get())}</button>
            </div>
            <p class=move || shelf.notice.with(Notice::css_class) role="status">
                {move || shelf.notice.with(|n| n.text().to_owned())}
            </p>
        </section>
    }
}

#[component]
fn ShelfPanel(shelf: AppState) -> impl IntoView {
    let search = RwSignal::new(String::new());
    let sort = RwSignal::new(SortKey::Title);
    let store_filter = RwSignal::new(None::<Store>);

    let entries = Memo::new(move |_| {
        shelf.revision.track();
        let query = ViewQuery {
            sort: sort.get(),
            store: store_filter.get(),
            search: search.get(),
        };
        shelf.repo.with_value(|r| view_shelf(r, &query).unwrap_or_default())
    });
    let counts = Memo::new(move |_| {
        shelf.revision.track();
        let library = shelf.library();
        (library.count(Store::Kindle), library.count(Store::Kobo))
    });

    view! {
        <section class="panel">
            <h2>"本棚"</h2>
            <p class="counts muted">
                {move || {
                    let (kindle, kobo) = counts.get();
                    counts_text(kindle, kobo, entries.with(Vec::len))
                }}
            </p>
            <div class="controls">
                <input
                    type="search"
                    aria-label="書名・著者で探す"
                    placeholder="書名・著者で探す"
                    prop:value=move || search.get()
                    on:input=move |event| search.set(event_target_value(&event))
                />
                <select class="sort" aria-label="並べ替え" on:change=move |event| sort.set(sort_from_value(&event_target_value(&event)))>
                    <option value="title">"書名順"</option>
                    <option value="author">"著者順"</option>
                </select>
                <select class="store" aria-label="ストアで絞り込む" on:change=move |event| store_filter.set(store_from_value(&event_target_value(&event)))>
                    <option value="all">"すべてのストア"</option>
                    <option value="kindle">"Kindleだけ"</option>
                    <option value="kobo">"楽天Koboだけ"</option>
                </select>
            </div>
            <Show when=move || entries.with(Vec::is_empty)>
                <p class="empty muted">{move || empty_shelf_message(desktop_bridge::is_desktop(), shelf.has_books())}</p>
            </Show>
            <ul class="shelf">
                <For
                    each=move || entries.with(|list| list.iter().map(card_model).collect::<Vec<_>>())
                    key=Clone::clone
                    children=|card| view! { <BookCard card=card /> }
                />
            </ul>
        </section>
    }
}

fn link_view(link: LinkModel) -> impl IntoView {
    let href = link.href.clone();
    let open_in_app = move |event: ev::MouseEvent| {
        if desktop_bridge::is_desktop() {
            event.prevent_default();
            desktop_bridge::open_store_page(&href);
        }
    };
    view! {
        <a class=link.css_class href=link.href target="_blank" rel="noopener noreferrer" on:click=open_in_app>
            {link.label}
        </a>
    }
}

#[component]
fn BookCard(card: BookCardModel) -> impl IntoView {
    let links = card.links.into_iter().map(link_view).collect_view();
    view! {
        <li class="book">
            {card.cover_src.map(|src| view! { <img class="cover" src=src alt="" loading="lazy" referrerpolicy="no-referrer" /> })}
            <div class="meta">
                <p class="title">{card.title}</p>
                <p class="authors">{card.authors}</p>
                <div class="links">{links}</div>
            </div>
        </li>
    }
}
