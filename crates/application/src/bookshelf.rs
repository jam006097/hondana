use hondana_domain::{
    Grouping, HandGrouping, Holding, Library, ShelfEntry, ShelfGroup, Store,
    StoreItemId, ViewQuery,
};

use crate::hand::{
    HandRepository, change_hand, clear_shelf, forget_hand, has_hand_changes,
    view_groups_with_hand,
};
use crate::refresh::{
    Login, RefreshPlan, RefreshStep, StoreReply, plan_refresh, refresh_store,
};
use crate::repository::{LibraryRepository, RepositoryError};
use crate::shelf::{StoreRead, read_store_list, record_opening, view_shelf};

pub trait ShelfStorage: LibraryRepository + HandRepository {
    fn keeps(&self) -> bool;
    fn set_keeping(&mut self, on: bool) -> Result<(), RepositoryError>;
    fn set_aside_unreadable(&self) -> bool;
    fn remembered_view(&self) -> Option<String>;
    fn remember_view(&mut self, choices: &str) -> Result<(), RepositoryError>;
}

pub struct Bookshelf {
    storage: Box<dyn ShelfStorage>,
}

impl core::fmt::Debug for Bookshelf {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Bookshelf").finish_non_exhaustive()
    }
}

impl Bookshelf {
    pub fn new(storage: impl ShelfStorage + 'static) -> Self {
        Self {
            storage: Box::new(storage),
        }
    }

    #[must_use]
    pub fn library(&self) -> Library {
        self.storage.load().unwrap_or_default()
    }

    pub fn view_shelf(
        &self,
        query: &ViewQuery,
    ) -> Result<Vec<ShelfEntry>, RepositoryError> {
        view_shelf(&*self.storage, query)
    }

    pub fn view_groups(
        &self,
        query: &ViewQuery,
        grouping: Grouping,
    ) -> Result<Vec<ShelfGroup>, RepositoryError> {
        view_groups_with_hand(&*self.storage, query, grouping)
    }

    pub fn read_store_list(
        &mut self,
        store: Store,
        holdings: Vec<Holding>,
    ) -> Result<StoreRead, RepositoryError> {
        read_store_list(&mut *self.storage, store, holdings)
    }

    pub fn plan_refresh(&self, login: impl Fn(Store) -> Login) -> RefreshPlan {
        plan_refresh(&self.library().stores(), login)
    }

    pub fn refresh_store(
        &mut self,
        store: Store,
        reply: Result<StoreReply, String>,
    ) -> RefreshStep {
        refresh_store(&mut *self.storage, store, reply)
    }

    pub fn record_opening(
        &mut self,
        store: Store,
        item: &StoreItemId,
    ) -> Result<bool, RepositoryError> {
        record_opening(&mut *self.storage, store, item)
    }

    pub fn change_hand(
        &mut self,
        change: impl FnOnce(&mut HandGrouping, &[ShelfEntry]),
    ) -> Result<(), RepositoryError> {
        change_hand(&mut *self.storage, change)
    }

    pub fn forget_hand(&mut self) -> Result<(), RepositoryError> {
        forget_hand(&mut *self.storage)
    }

    #[must_use]
    pub fn has_hand_changes(&self) -> bool {
        has_hand_changes(&*self.storage)
    }

    pub fn clear(&mut self) -> Result<(), RepositoryError> {
        clear_shelf(&mut *self.storage)
    }

    #[must_use]
    pub fn keeps(&self) -> bool {
        self.storage.keeps()
    }

    pub fn set_keeping(&mut self, on: bool) -> Result<(), RepositoryError> {
        self.storage.set_keeping(on)
    }

    #[must_use]
    pub fn set_aside_unreadable(&self) -> bool {
        self.storage.set_aside_unreadable()
    }

    #[must_use]
    pub fn remembered_view(&self) -> Option<String> {
        self.storage.remembered_view()
    }

    pub fn remember_view(
        &mut self,
        choices: &str,
    ) -> Result<(), RepositoryError> {
        self.storage.remember_view(choices)
    }
}
