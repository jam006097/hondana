use hondana_domain::Library;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepositoryError(String);

impl RepositoryError {
    pub fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }
}

impl core::fmt::Display for RepositoryError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for RepositoryError {}

pub trait LibraryRepository {
    fn load(&self) -> Result<Library, RepositoryError>;
    fn save(&mut self, library: &Library) -> Result<(), RepositoryError>;
}
