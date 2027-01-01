use hondana_domain::Store;

use crate::store_code::{store_code, store_from_code};

pub const LOGIN_EVENT: &str = "store-login";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoginNews {
    LibraryShown,
    LoginPageShown,
    Refused,
    ListRead,
}

impl LoginNews {
    pub const ALL: [Self; 4] = [
        Self::LibraryShown,
        Self::LoginPageShown,
        Self::Refused,
        Self::ListRead,
    ];

    pub fn is_final(self) -> bool {
        self != Self::LibraryShown
    }

    fn code(self) -> &'static str {
        match self {
            Self::LibraryShown => "library",
            Self::LoginPageShown => "login-page",
            Self::Refused => "refused",
            Self::ListRead => "list-read",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LoginReport {
    pub store: Store,
    pub news: LoginNews,
}

impl LoginReport {
    pub fn to_payload(self) -> String {
        format!("{} {}", store_code(self.store), self.news.code())
    }

    pub fn parse(payload: &str) -> Option<Self> {
        let (store, told) = payload.split_once(' ')?;
        let store = store_from_code(store)?;
        let news = LoginNews::ALL
            .into_iter()
            .find(|news| news.code() == told)?;
        Some(Self { store, news })
    }
}
