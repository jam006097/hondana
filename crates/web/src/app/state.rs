use std::time::Duration;

use hondana_adapters::desktop::{WAITING_READERS, store_code};
use hondana_adapters::presenter::{
    HelpTopic, NewBooks, Notice, StoreWindow, Words, import_message,
};
use hondana_adapters::{ImportError, ImportResult, parse_from_store};
use hondana_application::{
    import_holdings, preview_import, record_opening, refresh_known_books,
};
use hondana_domain::{Library, Store, StoreItemId};
use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::desktop_bridge;
use crate::device_storage::BrowserRepository;
use hondana_application::LibraryRepository;

pub(super) const READER_WARM_UP_AFTER: Duration = Duration::from_secs(3);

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
    pub(super) fn open() -> Self {
        Self {
            repo: StoredValue::new_local(BrowserRepository::open()),
            revision: RwSignal::new(0),
            notice: RwSignal::new(Notice::default()),
            reading: RwSignal::new(false),
            opening: RwSignal::new(Notice::default()),
            opening_busy: RwSignal::new(false),
            help: RwSignal::new(None),
            pending: RwSignal::new(None),
        }
    }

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
        let saved = self.repo.try_update_value(|repo| {
            import_holdings(repo, store, imported.holdings)
        });
        self.refresh();
        match saved {
            Some(Ok(count)) => {
                Notice::info(import_message(store, count, samples, skipped))
            }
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

    pub(super) fn apply_store_reply(
        self,
        store: Store,
        reply: Result<String, String>,
    ) {
        let message = match reply {
            Ok(payload) => self.import(parse_from_store(store, &payload)),
            Err(reason) => Notice::error(reason),
        };
        self.notice.set(message);
        self.reading.set(false);
    }

    pub(super) fn open_store_window(self, store: Store) {
        spawn_local(async move {
            let opened = desktop_bridge::open_store_window(store_code(store));
            let message = match opened.await {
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
        self.opening
            .set(Notice::info(StoreWindow::opening_book(store)));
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
        let moved = self
            .repo
            .try_update_value(|r| record_opening(r, store, &item));
        if matches!(moved, Some(Ok(true))) {
            self.refresh();
        }
    }

    pub(super) fn open_in_reader(self, store: Store, book_id: String) {
        if !self.start_opening(store) {
            return;
        }
        spawn_local(async move {
            let reply =
                desktop_bridge::open_in_reader(store_code(store), &book_id)
                    .await;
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
        self.pending.set(None);
        self.notice
            .set(Notice::info(StoreWindow::collecting_notice(store)));
        spawn_local(async move {
            self.apply_store_reply(
                store,
                desktop_bridge::collect_from_store(store_code(store)).await,
            );
        });
    }

    pub(super) fn stores_on_shelf(self) -> Vec<Store> {
        self.library().stores()
    }

    pub(super) fn look_for_new_books(self) {
        if self.reading.get_untracked() {
            return;
        }
        let stores = self.stores_on_shelf();
        spawn_local(async move {
            for store in stores {
                let found = peek(store).await;
                if self.reading.get_untracked() {
                    return;
                }
                if let Some(found) = found
                    && self.stores_on_shelf().contains(&store)
                {
                    self.consider(found);
                }
            }
        });
    }

    fn consider(self, found: ImportResult) {
        let store = found.store;
        let change = self
            .repo
            .with_value(|r| preview_import(r, store, &found.holdings).ok());
        let updated = self.repo.try_update_value(|r| {
            refresh_known_books(r, store, &found.holdings)
        });
        if matches!(updated, Some(Ok(true))) {
            self.refresh();
        }
        let asked = self
            .pending
            .with_untracked(|p| p.as_ref().map(|p| p.found.store));
        if asked.is_none_or(|asked_store| asked_store == store) {
            let news = change.filter(|change| change.has_new_books());
            self.pending.set(news.map(|news| PendingBooks {
                question: NewBooks::question(store, news),
                found,
            }));
        }
    }

    pub(super) fn accept_new_books(self) {
        if let Some(pending) = self.pending.get_untracked() {
            self.pending.set(None);
            let message = self.save_books(pending.found);
            self.notice.set(message);
        }
    }

    pub(super) fn toggle_help(self, topic: HelpTopic) {
        self.help.update(|open| {
            *open = if *open == Some(topic) {
                None
            } else {
                Some(topic)
            }
        });
    }
}

async fn peek(store: Store) -> Option<ImportResult> {
    let payload = desktop_bridge::peek_store(store_code(store)).await.ok()?;
    parse_from_store(store, &payload).ok()
}

fn prepare_readers(shelf: AppState) {
    let on_shelf = shelf.stores_on_shelf();
    for store in WAITING_READERS {
        if on_shelf.contains(&store) {
            spawn_local(desktop_bridge::prepare_reader(store_code(store)));
        }
    }
}

pub(super) fn start_desktop_helpers(shelf: AppState) {
    set_timeout(move || prepare_readers(shelf), READER_WARM_UP_AFTER);
    let look = move || shelf.look_for_new_books();
    set_timeout(look, NewBooks::first_check_after());
    let _every = set_interval_with_handle(look, NewBooks::check_every());
}
