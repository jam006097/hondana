use hondana_domain::{Holding, Store, StoreChange, StoreItemId};

use crate::repository::LibraryRepository;
use crate::shelf::{import_holdings, preview_arrivals, preview_import};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Login {
    SignedIn,
    Unsure,
    SignedOut,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RefreshPlan {
    pub read: Vec<Store>,
    pub unsure: Vec<Store>,
    pub left_out: Vec<Store>,
}

pub(crate) fn plan_refresh(
    on_shelf: &[Store],
    login: impl Fn(Store) -> Login,
) -> RefreshPlan {
    let mut plan = RefreshPlan::default();
    for store in Store::ALL {
        let planned = match (on_shelf.contains(&store), login(store)) {
            (true, _) | (false, Login::SignedIn) => &mut plan.read,
            (false, Login::Unsure) => &mut plan.unsure,
            (false, Login::SignedOut) => &mut plan.left_out,
        };
        planned.push(store);
    }
    plan
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoreReply {
    Unreadable,
    Broken(String),
    Listed(Vec<Holding>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RefreshStep {
    Updated {
        change: StoreChange,
        arrivals: Vec<StoreItemId>,
    },
    NothingReadable,
    ShelfCleared,
    Failed(String),
}

fn shelf_is_empty<R: LibraryRepository + ?Sized>(repository: &R) -> bool {
    !repository
        .load()
        .is_ok_and(|library| !library.stores().is_empty())
}

pub(crate) fn refresh_store<R: LibraryRepository + ?Sized>(
    repository: &mut R,
    store: Store,
    reply: Result<StoreReply, String>,
) -> RefreshStep {
    let reply = match reply {
        Ok(reply) => reply,
        Err(reason) => return RefreshStep::Failed(reason),
    };
    if shelf_is_empty(repository) {
        return RefreshStep::ShelfCleared;
    }
    match reply {
        StoreReply::Listed(holdings) if !holdings.is_empty() => {
            replace_store(repository, store, holdings)
        }
        StoreReply::Broken(reason) => RefreshStep::Failed(reason),
        StoreReply::Unreadable | StoreReply::Listed(_) => {
            RefreshStep::NothingReadable
        }
    }
}

fn replace_store<R: LibraryRepository + ?Sized>(
    repository: &mut R,
    store: Store,
    holdings: Vec<Holding>,
) -> RefreshStep {
    let change = match preview_import(repository, store, &holdings) {
        Ok(change) => change,
        Err(error) => return RefreshStep::Failed(error.to_string()),
    };
    let arrivals =
        preview_arrivals(repository, store, &holdings).unwrap_or_default();
    match import_holdings(repository, store, holdings) {
        Ok(_) => RefreshStep::Updated { change, arrivals },
        Err(error) => RefreshStep::Failed(error.to_string()),
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RefreshReport {
    pub changes: Vec<(Store, StoreChange)>,
    pub kept: Vec<Store>,
    pub unsure: Vec<Store>,
    pub failed: Vec<(Store, String)>,
}

impl RefreshReport {
    pub fn planned(plan: &RefreshPlan) -> Self {
        Self {
            unsure: plan.unsure.clone(),
            ..Self::default()
        }
    }

    pub fn record(&mut self, store: Store, step: RefreshStep) -> bool {
        match step {
            RefreshStep::Updated { change, .. } => {
                self.changes.push((store, change));
            }
            RefreshStep::NothingReadable => self.kept.push(store),
            RefreshStep::Failed(reason) => self.failed.push((store, reason)),
            RefreshStep::ShelfCleared => return false,
        }
        true
    }
}
