use std::time::Duration;

use hondana_adapters::desktop::{WAITING_READERS, store_code};
use hondana_adapters::presenter::{HelpTopic, Notice, Refresh, StoreWindow, Words, import_message};
use hondana_adapters::{ImportError, ImportResult, parse_from_store};
use hondana_application::{import_holdings, preview_import, record_opening};
use hondana_domain::{Library, Store, StoreChange, StoreItemId};
use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::desktop_bridge;
use crate::device_storage::BrowserRepository;
use hondana_application::LibraryRepository;

pub(super) const READER_WARM_UP_AFTER: Duration = Duration::from_secs(3);

enum Reread {
    Updated(StoreChange),
    NothingReadable,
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
        !self.library().stores().is_empty()
    }

    fn save_books(self, imported: ImportResult) -> Notice {
        let store = imported.store;
        let skipped = imported.skipped;
        let samples = imported.samples();
        let saved = self
            .repo
            .try_update_value(|repo| import_holdings(repo, store, imported.holdings));
        self.refresh();
        match saved {
            Some(Ok(count)) => Notice::info(import_message(store, count, samples, skipped)),
            Some(Err(error)) => Notice::error(error.to_string()),
            None => Notice::error(Words::IMPORT_FAILED),
        }
    }

    fn import(self, result: Result<ImportResult, ImportError>) -> Notice {
        match result {
            Ok(imported) => self.save_books(imported),
            Err(error) => Notice::error(error.to_string()),
        }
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

    fn remember_opening(self, store: Store, book_id: &str) {
        let Ok(item) = StoreItemId::parse(book_id) else {
            return;
        };
        let moved = self.repo.try_update_value(|r| record_opening(r, store, &item));
        if matches!(moved, Some(Ok(true))) {
            self.refresh();
        }
    }

    pub(super) fn open_in_reader(self, store: Store, book_id: String) {
        if !self.start_opening(store) {
            return;
        }
        spawn_local(async move {
            let reply = desktop_bridge::open_in_reader(store_code(store), &book_id).await;
            if reply.is_ok() {
                self.remember_opening(store, &book_id);
            }
            self.finish_opening(reply);
        });
    }

    pub(super) fn open_kindle_book(self, page: String, book_id: String) {
        if !self.start_opening(Store::Kindle) {
            return;
        }
        spawn_local(async move {
            if desktop_bridge::open_kindle_book(&page).await.is_err() {
                desktop_bridge::open_store_page(&page);
            }
            self.remember_opening(Store::Kindle, &book_id);
            self.finish_opening(Ok(()));
        });
    }

    pub(super) fn collect_from_store(self, store: Store) {
        if self.reading.get_untracked() {
            return;
        }
        self.reading.set(true);
        self.notice.set(Notice::info(StoreWindow::collecting_notice(store)));
        spawn_local(async move {
            self.apply_store_reply(store, desktop_bridge::collect_from_store(store_code(store)).await);
        });
    }

    pub(super) fn stores_on_shelf(self) -> Vec<Store> {
        self.library().stores()
    }

    pub(super) fn refresh_all(self) {
        let stores = self.stores_on_shelf();
        if self.reading.get_untracked() || stores.is_empty() {
            return;
        }
        self.reading.set(true);
        spawn_local(async move {
            let mut changes = Vec::new();
            let mut kept = Vec::new();
            for store in stores {
                self.notice.set(Notice::info(StoreWindow::collecting_notice(store)));
                match self.reread(store).await {
                    Ok(Some(Reread::Updated(change))) => changes.push((store, change)),
                    Ok(Some(Reread::NothingReadable)) => kept.push(store),
                    Ok(None) => {
                        self.reading.set(false);
                        return;
                    }
                    Err(reason) => {
                        self.notice
                            .set(Notice::error(Refresh::stopped(store, &reason, &changes)));
                        self.reading.set(false);
                        return;
                    }
                }
            }
            self.notice.set(Notice::info(Refresh::summary(&changes, &kept)));
            self.reading.set(false);
        });
    }

    async fn reread(self, store: Store) -> Result<Option<Reread>, String> {
        let payload = desktop_bridge::collect_from_store(store_code(store)).await?;
        if !self.stores_on_shelf().contains(&store) {
            return Ok(None);
        }
        let found = parse_from_store(store, &payload).map_err(|error| error.to_string())?;
        if found.holdings.is_empty() {
            return Ok(Some(Reread::NothingReadable));
        }
        let change = self
            .repo
            .with_value(|r| preview_import(r, store, &found.holdings))
            .map_err(|error| error.to_string())?;
        let saved = self
            .repo
            .try_update_value(|r| import_holdings(r, store, found.holdings));
        self.refresh();
        match saved {
            Some(Ok(_)) => Ok(Some(Reread::Updated(change))),
            Some(Err(error)) => Err(error.to_string()),
            None => Err(Words::IMPORT_FAILED.to_owned()),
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
            let on_shelf = shelf.stores_on_shelf();
            for store in WAITING_READERS.into_iter().filter(|store| on_shelf.contains(store)) {
                spawn_local(desktop_bridge::prepare_reader(store_code(store)));
            }
        },
        READER_WARM_UP_AFTER,
    );
}
