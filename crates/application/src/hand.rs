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

pub(crate) fn change_hand<R: LibraryRepository + HandRepository + ?Sized>(
    repository: &mut R,
    change: impl FnOnce(&mut HandGrouping, &[ShelfEntry]),
) -> Result<(), RepositoryError> {
    let entries = repository.load()?.view(&ViewQuery::default());
    let mut hand = repository.load_hand()?;
    change(&mut hand, &entries);
    repository.save_hand(&hand)
}

pub(crate) fn forget_hand<R: HandRepository + ?Sized>(
    repository: &mut R,
) -> Result<(), RepositoryError> {
    repository.save_hand(&HandGrouping::default())
}

pub(crate) fn has_hand_changes<R: HandRepository + ?Sized>(
    repository: &R,
) -> bool {
    repository.load_hand().is_ok_and(|hand| !hand.is_empty())
}

pub(crate) fn clear_shelf<R: LibraryRepository + HandRepository + ?Sized>(
    repository: &mut R,
) -> Result<(), RepositoryError> {
    clear_library(repository)?;
    forget_hand(repository)
}

pub(crate) fn view_groups_with_hand<
    R: LibraryRepository + HandRepository + ?Sized,
>(
    repository: &R,
    query: &ViewQuery,
    grouping: Grouping,
) -> Result<Vec<ShelfGroup>, RepositoryError> {
    let hand = repository.load_hand()?;
    view_groups_by_hand(repository, query, grouping, &hand)
}
