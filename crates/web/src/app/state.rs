use std::time::Duration;

use hondana_adapters::desktop::{
    LoginReport, WAITING_READERS, is_unreadable_reply, store_code,
};
use hondana_adapters::presenter::{
    BookAfterLogin, HelpTopic, LinkModel, LoginBoard, LoginState, Notice,
    OpeningReply, Refresh, RefreshPlan, RefreshReport, StoreWindow,
    UNREADABLE_SAVED_SHELF, UpdateState, Words, cleared_while_reading_notice,
    import_notice, kept_store_notice, opening_reply,
};
use hondana_adapters::{
    BookOpening, ImportError, ImportResult, parse_from_store, profile,
};
use hondana_application::{
    Bookshelf, RefreshStep, RepositoryError, StoreRead, StoreReply,
};
use hondana_domain::{HandGrouping, Library, ShelfEntry, Store, StoreItemId};
use hondana_storage::open_bookshelf;
use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::desktop_bridge;

const VISIT_STORES_AFTER: Duration = Duration::from_secs(3);
const STOP_WAITING_AFTER: Duration = Duration::from_secs(20);
const WAIT_FOR_LOGIN: Duration = Duration::from_mins(5);

#[derive(Clone, Copy)]
pub(super) struct AppState {
    pub(super) bookshelf: StoredValue<Bookshelf, LocalStorage>,
    pub(super) revision: RwSignal<u32>,
    pub(super) notice: RwSignal<Notice>,
    pub(super) reading: RwSignal<bool>,
    pub(super) opening: RwSignal<Notice>,
    pub(super) opening_busy: RwSignal<bool>,
    pub(super) help: RwSignal<Option<HelpTopic>>,
    pub(super) update: RwSignal<UpdateState>,
    pub(super) logins: RwSignal<LoginBoard>,
    pub(super) arrivals: RwSignal<Vec<(Store, StoreItemId)>>,
    after_login: StoredValue<BookAfterLogin<LinkModel>, LocalStorage>,
    cleared: StoredValue<(u32, u32)>,
}

impl AppState {
    pub(super) fn open() -> Self {
        Self {
            bookshelf: StoredValue::new_local(open_bookshelf()),
            revision: RwSignal::new(0),
            notice: RwSignal::new(Notice::default()),
            reading: RwSignal::new(false),
            opening: RwSignal::new(Notice::default()),
            opening_busy: RwSignal::new(false),
            help: RwSignal::new(None),
            update: RwSignal::new(UpdateState::default()),
            logins: RwSignal::new(LoginBoard::default()),
            arrivals: RwSignal::new(Vec::new()),
            after_login: StoredValue::new_local(BookAfterLogin::default()),
            cleared: StoredValue::new((0, 0)),
        }
        .told_of_unreadable_saved_shelf()
    }

    fn told_of_unreadable_saved_shelf(self) -> Self {
        if self.bookshelf.with_value(Bookshelf::set_aside_unreadable) {
            self.notice.set(Notice::guide(UNREADABLE_SAVED_SHELF));
        }
        self
    }

    pub(super) fn note_cleared(self) {
        self.cleared
            .update_value(|(times, _)| *times = times.wrapping_add(1));
    }

    fn cleared_while_reading(self) -> bool {
        self.cleared
            .with_value(|(times, at_start)| times != at_start)
    }

    pub(super) fn refresh(self) {
        self.revision.update(|n| *n = n.wrapping_add(1));
    }

    pub(super) fn library(self) -> Library {
        self.bookshelf.with_value(Bookshelf::library)
    }

    pub(super) fn remembered_view(self) -> Option<String> {
        self.bookshelf.with_value(Bookshelf::remembered_view)
    }

    pub(super) fn remember_view(self, choices: &str) {
        let _kept = self
            .bookshelf
            .try_update_value(|shelf| shelf.remember_view(choices));
    }

    pub(super) fn has_hand_changes(self) -> bool {
        self.revision.track();
        self.bookshelf.with_value(Bookshelf::has_hand_changes)
    }

    pub(super) fn change_hand(
        self,
        change: impl FnOnce(&mut HandGrouping, &[ShelfEntry]),
        done: &'static str,
    ) {
        let changed = self
            .bookshelf
            .try_update_value(|shelf| shelf.change_hand(change));
        self.tell_hand(changed, done);
    }

    pub(super) fn forget_hand(self, done: &'static str) {
        let forgot = self.bookshelf.try_update_value(Bookshelf::forget_hand);
        self.tell_hand(forgot, done);
    }

    fn tell_hand(
        self,
        changed: Option<Result<(), RepositoryError>>,
        done: &'static str,
    ) {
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
        let saved = self.bookshelf.try_update_value(|shelf| {
            shelf.read_store_list(store, imported.holdings)
        });
        if let Some(Ok(StoreRead::Replaced { arrivals, .. })) = &saved {
            self.welcome(store, arrivals.clone());
        }
        self.refresh();
        match saved {
            Some(Ok(StoreRead::Replaced { count, .. })) => {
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
            .bookshelf
            .try_update_value(|shelf| shelf.record_opening(store, &item));
        if matches!(moved, Some(Ok(true))) {
            self.refresh();
        }
    }

    pub(super) fn open_book(self, book: &LinkModel) {
        if !self.start_opening(book.store) {
            return;
        }
        self.after_login.update_value(BookAfterLogin::forget);
        let book = book.clone();
        spawn_local(async move {
            let reply = match profile(book.store).opening {
                BookOpening::Direct => {
                    desktop_bridge::open_kindle_book(&book.href).await
                }
                BookOpening::ThroughShelf => {
                    let code = store_code(book.store);
                    desktop_bridge::open_in_reader(code, &book.item_id).await
                }
            };
            self.after_opening(&book, reply);
        });
    }

    fn after_opening(self, book: &LinkModel, reply: Result<(), String>) {
        match opening_reply(book.store, reply) {
            OpeningReply::Opened => {
                self.remember_opening(book.store, &book.item_id);
                self.finish_opening(Ok(()));
            }
            OpeningReply::LogInFirst(asked) => self.wait_for_login(book, asked),
            OpeningReply::OpenElsewhere => {
                desktop_bridge::open_store_page(&book.href);
                self.remember_opening(book.store, &book.item_id);
                self.finish_opening(Ok(()));
            }
            OpeningReply::Refused(reason) => self.finish_opening(Err(reason)),
        }
    }

    fn wait_for_login(self, book: &LinkModel, asked: String) {
        let store = book.store;
        let ticket = self
            .after_login
            .try_update_value(|after| after.wait(store, book.clone()))
            .unwrap_or_default();
        set_timeout(
            move || {
                self.after_login.update_value(|after| after.run_out(ticket));
            },
            WAIT_FOR_LOGIN,
        );
        self.opening.set(Notice::guide(asked));
        self.opening_busy.set(false);
    }

    fn hear_login(self, report: LoginReport) {
        self.logins.update(|board| board.hear(report));
        let waiting = self.after_login.try_update_value(|a| a.hear(report));
        if let Some(book) = waiting.flatten() {
            self.open_book(&book);
        }
    }

    pub(super) fn collect_from_store(self, store: Store) {
        if self.reading.get_untracked() {
            return;
        }
        self.reading.set(true);
        self.cleared
            .update_value(|(times, at_start)| *at_start = *times);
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
        let plan = self.bookshelf.with_value(|shelf| {
            shelf.plan_refresh(|store| logins.state(store).login())
        });
        self.reading.set(true);
        spawn_local(async move {
            if let Some(outcome) = self.reread_all(plan).await {
                self.notice.set(outcome);
            }
            self.reading.set(false);
        });
    }

    async fn reread_all(self, plan: RefreshPlan) -> Option<Notice> {
        let mut report = RefreshReport::planned(&plan);
        for store in plan.read {
            self.notice
                .set(Notice::progress(StoreWindow::collecting_notice(store)));
            let reply = store_reply(store).await;
            if !report.record(store, self.reread(store, reply)) {
                return None;
            }
        }
        Some(Refresh::report(&report))
    }

    fn reread(
        self,
        store: Store,
        reply: Result<StoreReply, String>,
    ) -> RefreshStep {
        let step = self
            .bookshelf
            .try_update_value(|shelf| shelf.refresh_store(store, reply))
            .unwrap_or_else(|| {
                RefreshStep::Failed(Words::IMPORT_FAILED.to_owned())
            });
        if let RefreshStep::Updated { arrivals, .. } = &step {
            self.welcome(store, arrivals.clone());
        }
        self.refresh();
        step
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

async fn store_reply(store: Store) -> Result<StoreReply, String> {
    let reply = desktop_bridge::collect_from_store(store_code(store)).await;
    Ok(match reply {
        Err(reason) if is_unreadable_reply(&reason) => StoreReply::Unreadable,
        Err(reason) => return Err(reason),
        Ok(payload) => match parse_from_store(store, &payload) {
            Ok(found) => StoreReply::Listed(found.holdings),
            Err(error) => StoreReply::Broken(error.to_string()),
        },
    })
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
    desktop_bridge::on_login_report(move |report| shelf.hear_login(report));
    set_timeout(move || visit_stores(shelf), VISIT_STORES_AFTER);
    set_timeout(
        move || logins.update(LoginBoard::stop_waiting),
        STOP_WAITING_AFTER,
    );
}
