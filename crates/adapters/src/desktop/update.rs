use serde_json::json;

pub const UPDATE_BASE_URL: &str = "https://hondana-efk.pages.dev/desktop";
pub const MENU_CHECK_EVENT: &str = "check-for-updates";
pub const UPDATE_ENDPOINT: &str =
    "https://hondana-efk.pages.dev/desktop/latest.json";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateError {
    CheckFailed,
    NoUpdate,
    InstallFailed,
}

impl core::fmt::Display for UpdateError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::CheckFailed => {
                "新しい版を確かめられませんでした。ネットにつながっているか確かめて、もう一度押してください"
            },
            Self::NoUpdate => "新しい版はありません",
            Self::InstallFailed => {
                "更新できませんでした。時間をおいてもう一度試してください"
            }
        })
    }
}

impl std::error::Error for UpdateError {}

impl serde::Serialize for UpdateError {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

pub fn updater_pubkey(raw: &str) -> Option<&str> {
    let key = raw.trim();
    (!key.is_empty()).then_some(key)
}

pub fn update_platform(arch: &str) -> Option<&'static str> {
    match arch {
        "aarch64" | "arm64" => Some("darwin-aarch64"),
        "x86_64" => Some("darwin-x86_64"),
        _ => None,
    }
}

fn is_release_version(version: &str) -> bool {
    let parts: Vec<&str> = version.split('.').collect();
    parts.len() == 3
        && parts.iter().all(|part| {
            !part.is_empty() && part.chars().all(|c| c.is_ascii_digit())
        })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateRelease {
    version: String,
    platform: &'static str,
}

impl UpdateRelease {
    pub fn new(version: &str, arch: &str) -> Option<Self> {
        let platform = update_platform(arch)?;
        is_release_version(version).then(|| Self {
            version: version.to_owned(),
            platform,
        })
    }

    pub fn file_name(&self) -> String {
        format!("hondana-{}.app.tar.gz", self.platform)
    }

    pub fn url(&self) -> String {
        format!("{UPDATE_BASE_URL}/{}/{}", self.version, self.file_name())
    }
}

pub fn update_manifest(
    release: &UpdateRelease,
    signature: &str,
    pub_date: &str,
) -> String {
    json!({
        "version": release.version,
        "pub_date": pub_date,
        "platforms": {
            release.platform: { "signature": signature, "url": release.url() }
        }
    })
    .to_string()
}
