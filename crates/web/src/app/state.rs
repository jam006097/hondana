use std::time::Duration;

use hondana_adapters::desktop::store_code;
use hondana_adapters::presenter::{HelpTopic, NewBooks, Notice, StoreWindow, Words, import_message};
use hondana_adapters::{ImportError, ImportResult, parse_from_store};
use hondana_application::{import_holdings, preview_import};
use hondana_domain::{Library, Store};
use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::desktop_bridge;
use crate::device_storage::BrowserRepository;
use hondana_application::LibraryRepository;

pub(super) const KOBO_READER_WARM_UP_AFTER: Duration = Duration::from_secs(3);

#[derive(Clone, PartialEq, Eq)]
pub(super) struct PendingBooks {
    pub(super) question: String,
    pub(super) found: ImportResult,
}

#[derive(Clone, Copy)]
pub(super) struct AppState {
    pub(super) repo: StoredValue<BrowserRepository, LocalStorage>,
    pub(super) revision: RwSignal<u32>,
    pub(super) notice: RwSignal<Notice>,
    pub(super) reading: RwSignal<bool>,
    pub(super) opening: RwSignal<Notice>,
    pub(super) opening_busy: RwSignal<bool>,
    pub(super) help: RwSignal<Option<HelpTopic>>,
    pub(super) pending: RwSignal<Option<PendingBooks>>,
}

impl AppState {
    pub(super) fn refresh(self) {
        self.revision.update(|n| *n = n.wrapping_add(1));
    }

    pub(super) fn library(self) -> Library {
        self.repo.with_value(|r| r.load().unwrap_or_default())
    }

    pub(super) fn has_books(self) -> bool {
        self.revision.track();
        let library = self.library();
        Store::ALL.into_iter().any(|store| library.count(store) > 0)
    }

    pub(super) fn import(self, result: Result<ImportResult, ImportError>) -> Notice {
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
                    None => Notice::error(Words::IMPORT_FAILED),
                }
            }
            Err(error) => Notice::error(error.to_string()),
        };
        self.refresh();
        message
    }

    pub(super) fn apply(self, result: Result<ImportResult, ImportError>) {
        let message = self.import(result);
        self.notice.set(message);
    }

    pub(super) fn apply_store_reply(self, store: Store, reply: Result<String, String>) {
        let message = match reply {
            Ok(payload) => self.import(parse_from_store(store, &payload)),
            Err(reason) => Notice::error(reason),
        };
        self.notice.set(message);
        self.reading.set(false);
    }

    pub(super) fn open_store_window(self, store: Store) {
        spawn_local(async move {
            let message = match desktop_bridge::open_store_window(store_code(store)).await {
                Ok(()) => Notice::info(StoreWindow::opened_notice(store)),
                Err(reason) => Notice::error(reason),
            };
            self.notice.set(message);
        });
    }

    pub(super) fn start_opening(self, store: Store) -> bool {
        if self.opening_busy.get_untracked() {
            return false;
        }
        self.opening_busy.set(true);
        self.opening.set(Notice::info(StoreWindow::opening_book(store)));
        true
    }

    pub(super) fn finish_opening(self, reply: Result<(), String>) {
        self.opening
            .set(reply.err().map_or_else(Notice::default, Notice::error));
        self.opening_busy.set(false);
    }

    pub(super) fn open_kobo_book(self, book_id: String) {
        if !self.start_opening(Store::Kobo) {
            return;
        }
        spawn_local(async move {
            self.finish_opening(desktop_bridge::open_kobo_book(&book_id).await);
        });
    }

    pub(super) fn open_kindle_book(self, page: String) {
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

    pub(super) fn collect_from_store(self, store: Store) {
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

    pub(super) fn stores_on_shelf(self) -> Vec<Store> {
        let library = self.library();
        Store::ALL
            .into_iter()
            .filter(|store| library.count(*store) > 0)
            .collect()
    }

    pub(super) fn look_for_new_books(self) {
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

    pub(super) fn accept_new_books(self) {
        if let Some(pending) = self.pending.get_untracked() {
            self.pending.set(None);
            self.apply(Ok(pending.found));
        }
    }

    pub(super) fn toggle_help(self, topic: HelpTopic) {
        self.help
            .update(|open| *open = if *open == Some(topic) { None } else { Some(topic) });
    }
}

pub(super) fn start_desktop_helpers(shelf: AppState) {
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
