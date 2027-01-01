use super::notices::{Notice, UpdateNotice};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum UpdateState {
    #[default]
    NotAsked,
    Checking,
    Latest,
    CheckFailed(String),
    Available(String),
    Installing(String),
    InstallFailed {
        version: String,
        reason: String,
    },
}

impl UpdateState {
    #[must_use]
    pub fn found_at_start(self, found: Option<String>) -> Self {
        match found {
            Some(version) if self.offered().is_none() => {
                Self::Available(version)
            }
            _ => self,
        }
    }

    #[must_use]
    pub fn checked(self, reply: Result<Option<String>, String>) -> Self {
        if self.offered().is_some() {
            return self;
        }
        match reply {
            Ok(Some(version)) => Self::Available(version),
            Ok(None) => Self::Latest,
            Err(reason) => Self::CheckFailed(reason),
        }
    }

    #[must_use]
    pub fn installing(self) -> Self {
        self.offered()
            .map(|version| Self::Installing(version.to_owned()))
            .unwrap_or(self)
    }

    #[must_use]
    pub fn install_failed(self, reason: String) -> Self {
        match self.offered().map(str::to_owned) {
            Some(version) => Self::InstallFailed { version, reason },
            None => self,
        }
    }

    pub fn offered(&self) -> Option<&str> {
        match self {
            Self::Available(version)
            | Self::Installing(version)
            | Self::InstallFailed { version, .. } => Some(version),
            Self::NotAsked
            | Self::Checking
            | Self::Latest
            | Self::CheckFailed(_) => None,
        }
    }

    pub fn is_busy(&self) -> bool {
        matches!(self, Self::Checking | Self::Installing(_))
    }

    pub fn button_label(&self) -> &'static str {
        if self.offered().is_some() {
            UpdateNotice::BUTTON
        } else {
            UpdateNotice::CHECK_BUTTON
        }
    }

    pub fn status(&self) -> Notice {
        match self {
            Self::NotAsked => Notice::default(),
            Self::Checking => Notice::info(UpdateNotice::CHECKING),
            Self::Latest => Notice::info(UpdateNotice::LATEST),
            Self::Available(version) => {
                Notice::info(UpdateNotice::available(version))
            }
            Self::Installing(_) => Notice::info(UpdateNotice::INSTALLING),
            Self::CheckFailed(reason) | Self::InstallFailed { reason, .. } => {
                Notice::error(reason.as_str())
            }
        }
    }
}

pub fn version_label(running: Option<&str>) -> String {
    running.map_or_else(
        || String::from("バージョン"),
        |version| format!("バージョン {version}"),
    )
}
