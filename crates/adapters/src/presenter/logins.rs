use hondana_application::Login;
use hondana_domain::Store;

use crate::login_news::{LoginNews, LoginReport};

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
