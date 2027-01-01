use crate::decoration::{full_version_title, strip_labels};
use crate::series::closing_volume;
use crate::text::normalize_text;
use crate::values::Title;
use crate::volume::Volume;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct BookName {
    name: String,
    volume: Option<Volume>,
}

impl BookName {
    pub(crate) fn of(title: &Title) -> Self {
        Self::of_text(title.as_str())
    }

    pub(crate) fn of_full_version(title: &Title) -> Self {
        full_version_title(title.as_str())
            .map_or_else(|| Self::of(title), |full| Self::of_text(&full))
    }

    fn of_text(title: &str) -> Self {
        let (unlabelled, is_comics) = strip_labels(title);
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
