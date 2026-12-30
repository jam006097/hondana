use hondana_adapters::{ImportError, ImportResult, parse_import, parse_message};
use hondana_application::{clear_library, import_holdings, view_shelf};
use hondana_domain::{Author, Holding, Library, ShelfEntry, SortKey, Store, ViewQuery};
use leptos::ev;
use leptos::prelude::*;
use leptos::task::spawn_local;
use web_sys::HtmlInputElement;

use crate::bookmarklet;
use crate::device_storage::BrowserRepository;
use hondana_application::LibraryRepository;

#[derive(Clone, Copy)]
struct Shelf {
    repo: StoredValue<BrowserRepository, LocalStorage>,
    revision: RwSignal<u32>,
    notice: RwSignal<String>,
}

impl Shelf {
    fn refresh(self) {
        self.revision.update(|n| *n = n.wrapping_add(1));
    }

    fn library(self) -> Library {
        self.repo.with_value(|r| r.load().unwrap_or_default())
    }

    fn apply(self, result: Result<ImportResult, ImportError>) {
        let message = match result {
            Ok(imported) => {
                let store = imported.store;
                let skipped = imported.skipped;
                let saved = self
                    .repo
                    .try_update_value(|r| import_holdings(r, store, imported.holdings));
                match saved {
                    Some(Ok(count)) if skipped == 0 => format!("{}から{count}冊を取り込みました", store.label()),
                    Some(Ok(count)) => {
                        format!(
                            "{}から{count}冊を取り込みました（読めなかった{skipped}件は飛ばしました）",
                            store.label()
                        )
                    }
                    Some(Err(error)) => error.to_string(),
                    None => "取り込めませんでした".to_owned(),
                }
            }
            Err(error) => error.to_string(),
        };
        self.notice.set(message);
        self.refresh();
    }
}

fn app_origin() -> String {
    window().location().origin().unwrap_or_default()
}

fn is_import_mode() -> bool {
    window().location().hash().is_ok_and(|h| h == "#import")
}

fn authors_text(authors: &[Author]) -> String {
    authors.iter().map(Author::as_str).collect::<Vec<_>>().join("、")
}

fn store_from_value(value: &str) -> Option<Store> {
    match value {
        "kindle" => Some(Store::Kindle),
        "kobo" => Some(Store::Kobo),
        _ => None,
    }
}

fn sort_from_value(value: &str) -> SortKey {
    if value == "author" {
        SortKey::Author
    } else {
        SortKey::Title
    }
}

#[component]
pub fn App() -> impl IntoView {
    let shelf = Shelf {
        repo: StoredValue::new_local(BrowserRepository::open()),
        revision: RwSignal::new(0),
        notice: RwSignal::new(if is_import_mode() {
            "ストアのページから一覧が届くのを待っています…".to_owned()
        } else {
            String::new()
        }),
    };
    let last_message = StoredValue::new_local(String::new());
    let handle = window_event_listener(ev::message, move |event| {
        let Some(text) = event.data().as_string() else { return };
        if last_message.with_value(|last| *last == text) {
            return;
        }
        last_message.set_value(text.clone());
        shelf.apply(parse_message(&event.origin(), &text));
    });
    on_cleanup(move || handle.remove());

    view! {
        <header class="site-header">
            <h1>"まとめ本棚"</h1>
            <p class="lead">"KindleとKoboの本を1か所に並べます。読むときは各ストアのアプリやリーダーで開きます。"</p>
        </header>
        <main>
            <ImportPanel shelf=shelf />
            <ShelfPanel shelf=shelf />
        </main>
        <footer class="site-footer">
            <p>"ストアのログイン情報は預かりません。本の一覧はこのブラウザの外へ送りません。"</p>
            <p>"KindleはAmazon.com, Inc.またはその関連会社の商標です。楽天Koboは楽天グループ株式会社の商標です。このアプリは各社と関係ありません。"</p>
        </footer>
    }
}

#[component]
fn ImportPanel(shelf: Shelf) -> impl IntoView {
    let pasted = RwSignal::new(String::new());
    let persist = RwSignal::new(shelf.repo.with_value(BrowserRepository::persists));
    let kindle_href = bookmarklet::kindle_href(&app_origin());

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
                None => shelf.notice.set("ファイルを読めませんでした".to_owned()),
            }
        });
    };

    let toggle_persist = move |event: ev::Event| {
        let on = event_target_checked(&event);
        let result = shelf.repo.try_update_value(|r| r.set_persist(on));
        match result {
            Some(Ok(())) => {
                persist.set(on);
                shelf.notice.set(
                    if on {
                        "この端末に保存します"
                    } else {
                        "この端末の保存データを消しました"
                    }
                    .to_owned(),
                );
            }
            Some(Err(error)) => shelf.notice.set(error.to_string()),
            None => shelf.notice.set("設定を変えられませんでした".to_owned()),
        }
    };

    let clear_all = move |_| {
        let result = shelf.repo.try_update_value(clear_library);
        shelf.notice.set(match result {
            Some(Ok(())) => "本棚を空にしました".to_owned(),
            Some(Err(error)) => error.to_string(),
            None => "消せませんでした".to_owned(),
        });
        shelf.refresh();
    };

    view! {
        <section class="panel">
            <h2>"取り込む"</h2>
            <ol class="steps">
                <li>
                    "このボタンをブックマークバーへドラッグして登録します: "
                    <a class="bookmarklet" href=kindle_href>"Kindleの本棚を取り込む"</a>
                </li>
                <li>"Kindleの本棚ページ（read.amazon.co.jp）にいつも通りログインして開きます。"</li>
                <li>"登録したブックマークを押すと、このアプリのタブに一覧が届きます。"</li>
            </ol>
            <p class="muted">"楽天Kobo用は準備中です。"</p>
            <details>
                <summary>"一覧を貼り付けて取り込む"</summary>
                <textarea
                    rows="4"
                    placeholder="ブックマークレットがコピーした一覧を貼り付け"
                    prop:value=move || pasted.get()
                    on:input=move |event| pasted.set(event_target_value(&event))
                ></textarea>
                <button on:click=import_pasted>"貼り付けて取り込む"</button>
                <label class="file">"ファイルから取り込む " <input type="file" accept="application/json,.json" on:change=import_file /></label>
            </details>
            <div class="row">
                <label>
                    <input type="checkbox" prop:checked=move || persist.get() on:change=toggle_persist />
                    "この端末に保存する（オフならタブを閉じると消えます）"
                </label>
                <button class="danger" on:click=clear_all>"本棚を空にする"</button>
            </div>
            <p class="notice" role="status">{move || shelf.notice.get()}</p>
        </section>
    }
}

#[component]
fn ShelfPanel(shelf: Shelf) -> impl IntoView {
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
            <p class="muted">
                {move || {
                    let (kindle, kobo) = counts.get();
                    format!("Kindle {kindle}冊・楽天Kobo {kobo}冊・表示 {}冊", entries.with(Vec::len))
                }}
            </p>
            <div class="controls">
                <input
                    type="search"
                    placeholder="書名・著者で探す"
                    prop:value=move || search.get()
                    on:input=move |event| search.set(event_target_value(&event))
                />
                <select on:change=move |event| sort.set(sort_from_value(&event_target_value(&event)))>
                    <option value="title">"書名順"</option>
                    <option value="author">"著者順"</option>
                </select>
                <select on:change=move |event| store_filter.set(store_from_value(&event_target_value(&event)))>
                    <option value="all">"すべてのストア"</option>
                    <option value="kindle">"Kindleだけ"</option>
                    <option value="kobo">"楽天Koboだけ"</option>
                </select>
            </div>
            <ul class="shelf">
                <For
                    each=move || entries.get().into_iter().enumerate()
                    key=|(index, entry)| (*index, entry.title().as_str().to_owned())
                    children=move |(_, entry)| view! { <BookCard entry=entry /> }
                />
            </ul>
        </section>
    }
}

fn store_class(store: Store) -> &'static str {
    match store {
        Store::Kindle => "badge kindle",
        Store::Kobo => "badge kobo",
    }
}

fn holding_link(holding: &Holding) -> impl IntoView + use<> {
    let label = match holding.percent_read {
        Some(percent) => format!("{}で開く（{}%）", holding.store.label(), percent.value()),
        None => format!("{}で開く", holding.store.label()),
    };
    view! {
        <a class=store_class(holding.store) href=holding.open_url.as_str().to_owned() target="_blank" rel="noopener noreferrer">
            {label}
        </a>
    }
}

#[component]
fn BookCard(entry: ShelfEntry) -> impl IntoView {
    let cover = entry.cover_url().map(|url| url.as_str().to_owned());
    let title = entry.title().as_str().to_owned();
    let authors = authors_text(entry.authors());
    let links = entry.holdings().iter().map(holding_link).collect_view();
    view! {
        <li class="book">
            {cover.map(|src| view! { <img class="cover" src=src alt="" loading="lazy" referrerpolicy="no-referrer" /> })}
            <div class="meta">
                <p class="title">{title}</p>
                <p class="authors">{authors}</p>
                <div class="links">{links}</div>
            </div>
        </li>
    }
}
