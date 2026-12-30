#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DomainError {
    EmptyTitle,
    EmptyAuthor,
    EmptyStoreItemId,
    NotHttpsUrl,
    PercentOutOfRange,
}

impl core::fmt::Display for DomainError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let message = match self {
            Self::EmptyTitle => "書名が空です",
            Self::EmptyAuthor => "著者名が空です",
            Self::EmptyStoreItemId => "ストア内IDが空です",
            Self::NotHttpsUrl => "https のURLではありません",
            Self::PercentOutOfRange => "読書率は0から100の間です",
        };
        f.write_str(message)
    }
}

impl std::error::Error for DomainError {}
