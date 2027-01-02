use hondana_application::Login;
use hondana_domain::Store;

use crate::login_news::{LoginNews, LoginReport};
use crate::presenter::StoreWindow;
use crate::store_profile::{BookOpening, profile};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum LoginState {
    #[default]
    Checking,
    Unknown,
    SignedIn,
    SignedOut,
    Refused,
}

impl LoginState {
    pub const ALL: [Self; 5] = [
        Self::Checking,
        Self::Unknown,
        Self::SignedIn,
        Self::SignedOut,
        Self::Refused,
    ];

    #[must_use]
    pub fn after(self, news: LoginNews) -> Self {
        match news {
            LoginNews::LibraryShown if self == Self::Refused => self,
            LoginNews::LibraryShown | LoginNews::ListRead => Self::SignedIn,
            LoginNews::LoginPageShown => Self::SignedOut,
            LoginNews::Refused => Self::Refused,
        }
    }

    pub fn login(self) -> Login {
        match self {
            Self::SignedIn => Login::SignedIn,
            Self::Checking | Self::Unknown => Login::Unsure,
            Self::SignedOut | Self::Refused => Login::SignedOut,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Checking => "確認中…",
            Self::Unknown => "確認できません",
            Self::SignedIn => "ログイン済み",
            Self::SignedOut | Self::Refused => "未ログイン",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Checking => "checking",
            Self::Unknown => "unknown",
            Self::SignedIn => "in",
            Self::SignedOut | Self::Refused => "out",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoginBoard(Vec<(Store, LoginState)>);

impl Default for LoginBoard {
    fn default() -> Self {
        let checking = |store| (store, LoginState::Checking);
        Self(Store::ALL.into_iter().map(checking).collect())
    }
}

impl LoginBoard {
    pub fn state(&self, store: Store) -> LoginState {
        self.0
            .iter()
            .find(|(known, _)| *known == store)
            .map_or(LoginState::Unknown, |(_, state)| *state)
    }

    pub fn hear(&mut self, report: LoginReport) {
        for (store, state) in &mut self.0 {
            if *store == report.store {
                *state = state.after(report.news);
            }
        }
    }

    pub fn stop_waiting(&mut self) {
        for (_, state) in &mut self.0 {
            if *state == LoginState::Checking {
                *state = LoginState::Unknown;
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpeningReply {
    Opened,
    LogInFirst(String),
    OpenElsewhere,
    Refused(String),
}

pub fn opening_reply(store: Store, reply: Result<(), String>) -> OpeningReply {
    let Err(reason) = reply else {
        return OpeningReply::Opened;
    };
    if reason == StoreWindow::login_to_read_notice(store) {
        OpeningReply::LogInFirst(reason)
    } else if profile(store).opening == BookOpening::Direct
        && reason != StoreWindow::WINDOW_CLOSED
    {
        OpeningReply::OpenElsewhere
    } else {
        OpeningReply::Refused(reason)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BookAfterLogin<T> {
    waiting: Option<(Store, T, u32)>,
    tickets: u32,
}

impl<T> Default for BookAfterLogin<T> {
    fn default() -> Self {
        Self {
            waiting: None,
            tickets: 0,
        }
    }
}

impl<T> BookAfterLogin<T> {
    pub fn wait(&mut self, store: Store, book: T) -> u32 {
        self.tickets = self.tickets.wrapping_add(1);
        self.waiting = Some((store, book, self.tickets));
        self.tickets
    }

    pub fn forget(&mut self) {
        self.waiting = None;
    }

    pub fn run_out(&mut self, ticket: u32) {
        if self.waiting.as_ref().is_some_and(|(_, _, t)| *t == ticket) {
            self.waiting = None;
        }
    }

    pub fn hear(&mut self, report: LoginReport) -> Option<T> {
        let shelf_shown = matches!(
            report.news,
            LoginNews::LibraryShown | LoginNews::ListRead
        );
        let ours = self
            .waiting
            .as_ref()
            .is_some_and(|(store, _, _)| *store == report.store);
        if !(shelf_shown && ours) {
            return None;
        }
        self.waiting.take().map(|(_, book, _)| book)
    }
}
