use std::time::Duration;

use hondana_adapters::desktop::{
    WAITING_READERS, is_unreadable_reply, store_code,
};
use hondana_adapters::presenter::{
    HelpTopic, LoginBoard, LoginState, Notice, Refresh, RefreshPlan,
    RefreshReport, StoreWindow, UNREADABLE_SAVED_SHELF, UpdateState, Words,
    cleared_while_reading_notice, import_notice, kept_store_notice,
};
use hondana_adapters::{ImportError, ImportResult, parse_from_store};
use hondana_application::{
    StoreRead, import_holdings, preview_arrivals, preview_import,
    read_store_list, record_opening,
};
use hondana_domain::{
    HandGrouping, Holding, Library, ShelfEntry, Store, StoreChange,
    StoreItemId, ViewQuery,
};
use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::desktop_bridge;
use crate::device_storage::BrowserRepository;
use hondana_application::LibraryRepository;

const VISIT_STORES_AFTER: Duration = Duration::from_secs(3);
const STOP_WAITING_AFTER: Duration = Duration::from_secs(20);

enum Reread {
    Updated(StoreChange),
    NothingReadable,
    ShelfCleared,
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
    pub(super) update: RwSignal<UpdateState>,
    pub(super) logins: RwSignal<LoginBoard>,
    pub(super) arrivals: RwSignal<Vec<(Store, StoreItemId)>>,
    cleared: RwSignal<u32>,
    cleared_at_start: RwSignal<u32>,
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
            update: RwSignal::new(UpdateState::default()),
            logins: RwSignal::new(LoginBoard::default()),
            arrivals: RwSignal::new(Vec::new()),
            cleared: RwSignal::new(0),
            cleared_at_start: RwSignal::new(0),
        }
        .told_of_unreadable_saved_shelf()
    }

    fn told_of_unreadable_saved_shelf(self) -> Self {
        if self
            .repo
            .with_value(BrowserRepository::kept_unreadable_shelf)
        {
            self.notice.set(Notice::guide(UNREADABLE_SAVED_SHELF));
        }
        self
    }

    pub(super) fn note_cleared(self) {
        self.cleared.update(|n| *n = n.wrapping_add(1));
    }

    fn cleared_while_reading(self) -> bool {
        self.cleared.get_untracked() != self.cleared_at_start.get_untracked()
    }

    pub(super) fn refresh(self) {
        self.revision.update(|n| *n = n.wrapping_add(1));
    }

    pub(super) fn library(self) -> Library {
        self.repo.with_value(|r| r.load().unwrap_or_default())
    }

    pub(super) fn remembered_view(self) -> Option<String> {
        self.repo.with_value(BrowserRepository::remembered_view)
    }

    pub(super) fn remember_view(self, choices: &str) {
        let _kept = self.repo.with_value(|r| r.remember_view(choices));
    }

    pub(super) fn has_hand_changes(self) -> bool {
        self.revision.track();
        self.repo.with_value(|r| !r.hand().is_empty())
    }

    pub(super) fn change_hand(
        self,
        change: impl FnOnce(&mut HandGrouping, &[ShelfEntry]),
        done: &'static str,
    ) {
        let entries = self.library().view(&ViewQuery::default());
        let changed = self
            .repo
            .try_update_value(|r| r.change_hand(|h| change(h, &entries)));
        self.notice.set(match changed {
            Some(Ok(())) => Notice::info(done),
            Some(Err(error)) => Notice::error(error.to_string()),
            None => Notice::error(Words::SAVE_FAILED),
        });
        self.refresh();
    }

    pub(super) fn has_books(self) -> bool {
        self.revision.track();
        !self.library().stores().is_empty()
    }

    fn save_books(self, imported: ImportResult) -> Notice {
        let store = imported.store;
        let skipped = imported.skipped;
        let samples = imported.samples();
        let came = self.arrivals_in(store, &imported.holdings);
        let saved = self.repo.try_update_value(|repo| {
            read_store_list(repo, store, imported.holdings)
        });
        if matches!(saved, Some(Ok(StoreRead::Replaced(_)))) {
            self.welcome(store, came);
        }
        self.refresh();
        match saved {
            Some(Ok(StoreRead::Replaced(count))) => {
                import_notice(store, count, samples, skipped)
            }
            Some(Ok(StoreRead::KeptOnEmptyList)) => {
                kept_store_notice(store, skipped)
            }
            Some(Err(error)) => Notice::error(error.to_string()),
            None => Notice::error(Words::IMPORT_FAILED),
        }
    }

    fn import(self, result: Result<ImportResult, ImportError>) -> Notice {
        match result {
            Ok(imported) if self.cleared_while_reading() => {
                cleared_while_reading_notice(imported.store)
            }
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

    pub(super) fn is_signed_in(self, store: Store) -> bool {
        self.logins
            .with(|board| board.state(store) == LoginState::SignedIn)
    }

    pub(super) fn open_store_window(self, store: Store) {
        spawn_local(async move {
            let opened = desktop_bridge::open_store_window(store_code(store));
            let message = match opened.await {
                Ok(()) if self.is_signed_in(store) => Notice::default(),
                Ok(()) => Notice::guide(StoreWindow::opened_notice(store)),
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
            .set(Notice::progress(StoreWindow::opening_book(store)));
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
        self.cleared_at_start.set(self.cleared.get_untracked());
        self.notice
            .set(Notice::progress(StoreWindow::collecting_notice(store)));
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

    pub(super) fn refresh_all(self) {
        let on_shelf = self.stores_on_shelf();
        if self.reading.get_untracked() || on_shelf.is_empty() {
            return;
        }
        let logins = self.logins.get_untracked();
        let plan = Refresh::plan(&on_shelf, |store| logins.state(store));
        self.reading.set(true);
        spawn_local(async move {
            if let Some(outcome) = self.reread_all(plan).await {
                self.notice.set(outcome);
            }
            self.reading.set(false);
        });
    }

    async fn reread_all(self, plan: RefreshPlan) -> Option<Notice> {
        let mut report = RefreshReport {
            unsure: plan.unsure,
            ..RefreshReport::default()
        };
        for store in plan.read {
            self.notice
                .set(Notice::progress(StoreWindow::collecting_notice(store)));
            match self.reread(store).await {
                Ok(Reread::Updated(change)) => {
                    report.changes.push((store, change));
                }
                Ok(Reread::NothingReadable) => report.kept.push(store),
                Ok(Reread::ShelfCleared) => return None,
                Err(reason) => report.failed.push((store, reason)),
            }
        }
        Some(Refresh::report(&report))
    }

    async fn reread(self, store: Store) -> Result<Reread, String> {
        let payload = readable_reply(store).await?;
        if self.stores_on_shelf().is_empty() {
            return Ok(Reread::ShelfCleared);
        }
        let Some(payload) = payload else {
            return Ok(Reread::NothingReadable);
        };
        let found = parse_from_store(store, &payload)
            .map_err(|error| error.to_string())?;
        if found.holdings.is_empty() {
            return Ok(Reread::NothingReadable);
        }
        self.replace_books(store, found.holdings)
            .map(Reread::Updated)
    }

    fn replace_books(
        self,
        store: Store,
        holdings: Vec<Holding>,
    ) -> Result<StoreChange, String> {
        let change = self
            .repo
            .with_value(|r| preview_import(r, store, &holdings))
            .map_err(|error| error.to_string())?;
        let came = self.arrivals_in(store, &holdings);
        let saved = self
            .repo
            .try_update_value(|r| import_holdings(r, store, holdings));
        if matches!(saved, Some(Ok(_))) {
            self.welcome(store, came);
        }
        self.refresh();
        match saved {
            Some(Ok(_)) => Ok(change),
            Some(Err(error)) => Err(error.to_string()),
            None => Err(Words::IMPORT_FAILED.to_owned()),
        }
    }

    fn arrivals_in(self, store: Store, fresh: &[Holding]) -> Vec<StoreItemId> {
        self.repo
            .with_value(|r| preview_arrivals(r, store, fresh))
            .unwrap_or_default()
    }

    fn welcome(self, store: Store, came: Vec<StoreItemId>) {
        if came.is_empty() {
            return;
        }
        self.arrivals.update(|list| {
            let mut fresh: Vec<(Store, StoreItemId)> =
                came.into_iter().map(|item| (store, item)).collect();
            list.retain(|old| !fresh.contains(old));
            fresh.append(list);
            *list = fresh;
        });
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

async fn readable_reply(store: Store) -> Result<Option<String>, String> {
    match desktop_bridge::collect_from_store(store_code(store)).await {
        Err(reason) if is_unreadable_reply(&reason) => Ok(None),
        reply => reply.map(Some),
    }
}

fn visit_stores(shelf: AppState) {
    let on_shelf = shelf.stores_on_shelf();
    for store in Store::ALL {
        let code = store_code(store);
        if WAITING_READERS.contains(&store) && on_shelf.contains(&store) {
            spawn_local(desktop_bridge::prepare_reader(code));
        } else {
            spawn_local(desktop_bridge::check_login(code));
        }
    }
}

pub(super) fn start_desktop_helpers(shelf: AppState) {
    let logins = shelf.logins;
    desktop_bridge::on_login_report(move |report| {
        logins.update(|board| board.hear(report));
    });
    set_timeout(move || visit_stores(shelf), VISIT_STORES_AFTER);
    set_timeout(
        move || logins.update(LoginBoard::stop_waiting),
        STOP_WAITING_AFTER,
    );
}
