use crate::error::DomainError;

fn non_blank(raw: &str, error: DomainError) -> Result<String, DomainError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        Err(error)
    } else {
        Ok(trimmed.to_owned())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Title(String);

impl Title {
    pub fn parse(raw: &str) -> Result<Self, DomainError> {
        non_blank(raw, DomainError::EmptyTitle).map(Self)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Author(String);

impl Author {
    pub fn parse(raw: &str) -> Result<Self, DomainError> {
        non_blank(raw, DomainError::EmptyAuthor).map(Self)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct StoreItemId(String);

impl StoreItemId {
    pub fn parse(raw: &str) -> Result<Self, DomainError> {
        non_blank(raw, DomainError::EmptyStoreItemId).map(Self)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct HttpsUrl {
    raw: String,
    host: String,
}

impl HttpsUrl {
    const SCHEME: &'static str = "https://";

    pub fn parse(raw: &str) -> Result<Self, DomainError> {
        let has_unsafe_char = raw.chars().any(|c| {
            c.is_whitespace()
                || c.is_control()
                || matches!(c, '"' | '\'' | '<' | '>' | '\\' | '`')
        });
        let rest = raw
            .strip_prefix(Self::SCHEME)
            .ok_or(DomainError::NotHttpsUrl)?;
        let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
        let host = authority
            .split(':')
            .next()
            .unwrap_or_default()
            .to_ascii_lowercase();
        if has_unsafe_char || authority.contains('@') || host.is_empty() {
            return Err(DomainError::NotHttpsUrl);
        }
        Ok(Self {
            raw: raw.to_owned(),
            host,
        })
    }

    pub fn as_str(&self) -> &str {
        &self.raw
    }

    pub fn host(&self) -> &str {
        &self.host
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Percent(u8);

impl Percent {
    pub fn new(value: u8) -> Result<Self, DomainError> {
        if value <= 100 {
            Ok(Self(value))
        } else {
            Err(DomainError::PercentOutOfRange)
        }
    }

    pub fn value(self) -> u8 {
        self.0
    }
}
