use crate::decoration::strip_labels;
use crate::series::closing_volume;
use crate::{Title, Volume, normalize_text};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct BookName {
    name: String,
    volume: Option<Volume>,
}

impl BookName {
    pub(crate) fn of(title: &Title) -> Self {
        let (unlabelled, is_comics) = strip_labels(title.as_str());
        closing_volume(unlabelled, is_comics).map_or_else(
            || Self {
                name: normalize_text(unlabelled),
                volume: None,
            },
            |series| Self {
                name: normalize_text(series.name()),
                volume: series.volume(),
            },
        )
    }
}
