use std::time::Duration;

use hondana_domain::Store;

use super::{PageState, Probe};
use crate::import::store_for_origin;
use crate::presenter::StoreWindow;
use crate::store_code::store_from_code;

pub const POLL_INTERVAL: Duration = Duration::from_millis(500);
pub const MAX_PAGE_CHECKS: u32 = 40;
pub const MAX_READER_CHECKS: u32 = 100;
pub const READER_POLL: Duration = Duration::from_millis(200);
pub const MAX_PROBES: u32 = 600;
const CHECKS_BEFORE_ASKING_TO_LOG_IN: u32 = 10;

pub const UNREADABLE_REPLY: &str = "の返事を読めませんでした";

pub fn is_unreadable_reply(reason: &str) -> bool {
    reason.ends_with(UNREADABLE_REPLY)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FixedNotice(&'static str);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CollectError {
    Fixed(FixedNotice),
    LoginNeeded(Store),
    LoginNeededToRead(Store),
    OnPage(String),
    Window(String),
}

impl CollectError {
    pub const UNKNOWN_STORE: Self =
        Self::Fixed(FixedNotice("対応していないストアです"));

    pub const NOT_A_STORE_PAGE: Self =
        Self::Fixed(FixedNotice("ストアの公式ページ以外は開きません"));

    pub const WINDOW_GONE: Self =
        Self::Fixed(FixedNotice(StoreWindow::WINDOW_CLOSED));

    pub const NOT_ON_STORE: Self = Self::Fixed(FixedNotice(
        "ログインの窓がストアのページを表示していません。ログインして本棚を開いてから読み込んでください",
    ));

    pub const UNKNOWN_BOOK: Self = Self::Fixed(FixedNotice(
        "この本を開けませんでした。ストアから読み込み直してください",
    ));

    pub const PAGE_TOO_SLOW: Self = Self::Fixed(FixedNotice(
        "ストアのページが時間内に開きませんでした。もう一度押してください",
    ));

    pub const TOO_SLOW: Self = Self::Fixed(FixedNotice(
        "本棚の読み込みが時間内に終わりませんでした。もう一度押してください",
    ));
}

impl core::fmt::Display for CollectError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Fixed(FixedNotice(text)) => f.write_str(text),
            Self::LoginNeeded(store) => {
                f.write_str(&StoreWindow::login_needed_notice(*store))
            }
            Self::LoginNeededToRead(store) => {
                f.write_str(&StoreWindow::login_to_read_notice(*store))
            }
            Self::OnPage(message) => f.write_str(message),
            Self::Window(reason) => {
                write!(f, "窓を開けませんでした: {reason}")
            }
        }
    }
}

impl std::error::Error for CollectError {}

impl CollectError {
    #[must_use]
    pub fn while_opening_a_book(self) -> Self {
        if let Self::LoginNeeded(store) = self {
            Self::LoginNeededToRead(store)
        } else {
            self
        }
    }
}

impl serde::Serialize for CollectError {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step<T> {
    Proceed(T),
    KeepWaiting,
    Stop(CollectError),
}

pub fn parse_store_code(code: &str) -> Result<Store, CollectError> {
    store_from_code(code).ok_or(CollectError::UNKNOWN_STORE)
}

pub fn page_reply(
    reply: Option<String>,
    window_is_open: bool,
) -> Result<String, CollectError> {
    match reply {
        Some(raw) => Ok(raw),
        None if window_is_open => Ok(String::new()),
        None => Err(CollectError::WINDOW_GONE),
    }
}

pub fn store_page_shown(
    store: Store,
    origin: Option<&str>,
    window_is_open: bool,
) -> Result<(), CollectError> {
    match origin {
        Some(origin) if store_for_origin(origin) == Some(store) => Ok(()),
        None if !window_is_open => Err(CollectError::WINDOW_GONE),
        _ => Err(CollectError::NOT_ON_STORE),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LibraryWait {
    store: Store,
    checks: u32,
    elsewhere_in_a_row: u32,
}

impl LibraryWait {
    pub fn new(store: Store) -> Self {
        Self {
            store,
            checks: 0,
            elsewhere_in_a_row: 0,
        }
    }

    pub fn observe(&mut self, state: PageState) -> Step<()> {
        self.checks = self.checks.saturating_add(1);
        match state {
            PageState::Ready => return Step::Proceed(()),
            PageState::Loading => self.elsewhere_in_a_row = 0,
            PageState::Elsewhere => {
                self.elsewhere_in_a_row =
                    self.elsewhere_in_a_row.saturating_add(1);
            }
        }
        if self.elsewhere_in_a_row >= CHECKS_BEFORE_ASKING_TO_LOG_IN {
            Step::Stop(CollectError::LoginNeeded(self.store))
        } else if self.checks >= MAX_PAGE_CHECKS {
            Step::Stop(CollectError::PAGE_TOO_SLOW)
        } else {
            Step::KeepWaiting
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CollectWait {
    store: Store,
    probes: u32,
}

impl CollectWait {
    pub fn new(store: Store) -> Self {
        Self { store, probes: 0 }
    }

    pub fn observe(&mut self, probe: Probe) -> Step<String> {
        self.probes = self.probes.saturating_add(1);
        match probe {
            Probe::Done(payload) => Step::Proceed(payload),
            Probe::LoginNeeded => {
                Step::Stop(CollectError::LoginNeeded(self.store))
            }
            Probe::Failed(message) => Step::Stop(CollectError::OnPage(message)),
            Probe::Waiting if self.probes >= MAX_PROBES => {
                Step::Stop(CollectError::TOO_SLOW)
            }
            Probe::Waiting => Step::KeepWaiting,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReaderWait {
    store: Store,
    checks: u32,
}

impl ReaderWait {
    pub fn new(store: Store) -> Self {
        Self { store, checks: 0 }
    }

    pub fn observe(&mut self, state: PageState, probe: Probe) -> Step<()> {
        self.checks = self.checks.saturating_add(1);
        match (state, probe) {
            (PageState::Elsewhere, _) => Step::Proceed(()),
            (_, Probe::LoginNeeded) => {
                Step::Stop(CollectError::LoginNeeded(self.store))
            }
            (_, Probe::Failed(message)) => {
                Step::Stop(CollectError::OnPage(message))
            }
            _ if self.checks >= MAX_READER_CHECKS => {
                Step::Stop(CollectError::PAGE_TOO_SLOW)
            }
            _ => Step::KeepWaiting,
        }
    }
}
