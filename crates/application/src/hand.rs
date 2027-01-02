use hondana_domain::{
    Grouping, HandGrouping, ShelfEntry, ShelfGroup, ViewQuery,
};

use crate::repository::{LibraryRepository, RepositoryError};
use crate::shelf::{clear_library, view_groups_by_hand};

pub trait HandRepository {
    fn load_hand(&self) -> Result<HandGrouping, RepositoryError>;
    fn save_hand(&mut self, hand: &HandGrouping)
    -> Result<(), RepositoryError>;
}

pub fn change_hand<R: LibraryRepository + HandRepository>(
    repository: &mut R,
    change: impl FnOnce(&mut HandGrouping, &[ShelfEntry]),
) -> Result<(), RepositoryError> {
    let entries = repository.load()?.view(&ViewQuery::default());
    let mut hand = repository.load_hand()?;
    change(&mut hand, &entries);
    repository.save_hand(&hand)
}

pub fn forget_hand<R: HandRepository>(
    repository: &mut R,
) -> Result<(), RepositoryError> {
    repository.save_hand(&HandGrouping::default())
}

pub fn has_hand_changes<R: HandRepository>(repository: &R) -> bool {
    repository.load_hand().is_ok_and(|hand| !hand.is_empty())
}

pub fn clear_shelf<R: LibraryRepository + HandRepository>(
    repository: &mut R,
) -> Result<(), RepositoryError> {
    clear_library(repository)?;
    forget_hand(repository)
}

pub fn view_groups_with_hand<R: LibraryRepository + HandRepository>(
    repository: &R,
    query: &ViewQuery,
    grouping: Grouping,
) -> Result<Vec<ShelfGroup>, RepositoryError> {
    let hand = repository.load_hand()?;
    view_groups_by_hand(repository, query, grouping, &hand)
}
