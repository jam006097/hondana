use hondana_domain::{Store, StoreChange};

pub fn import_message(
    store: Store,
    count: usize,
    samples: usize,
    skipped: usize,
) -> String {
    let remarks: Vec<String> = [
        (samples > 0)
            .then(|| format!("ほかにサンプル{samples}冊。初めは隠しています")),
        (skipped > 0).then(|| format!("読めなかった{skipped}件は飛ばしました")),
    ]
    .into_iter()
    .flatten()
    .collect();
    let done = format!("{}から{count}冊を取り込みました", store.label());
    if remarks.is_empty() {
        done
    } else {
        format!("{done}（{}）", remarks.join("。"))
    }
}

pub fn empty_shelf_message(filtered: bool) -> &'static str {
    if filtered {
        "条件に合う本がありません。検索語や絞り込みを変えるか、「サンプルも表示」があれば押してください。"
    } else {
        "まだ本がありません。上の「…から読み込む」を押すと、ここに並びます。"
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum Tone {
    #[default]
    Info,
    Error,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Notice {
    text: String,
    tone: Tone,
}

impl Notice {
    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn info(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            tone: Tone::Info,
        }
    }

    pub fn error(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            tone: Tone::Error,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    pub fn is_error(&self) -> bool {
        self.tone == Tone::Error
    }

    pub fn css_class(&self) -> &'static str {
        match self.tone {
            Tone::Info => "notice",
            Tone::Error => "notice notice-error",
        }
    }
}

pub fn clear_button_label(armed: bool) -> &'static str {
    if armed {
        "もう一度押すと空にします"
    } else {
        "本棚を空にする"
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UpdateNotice;

impl UpdateNotice {
    pub const BUTTON: &'static str = "更新して再起動";
    pub const INSTALLING: &'static str =
        "更新しています。終わるとアプリが再起動します…";

    pub fn available(version: &str) -> String {
        format!("新しい版（{version}）があります")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NewBooks;

impl NewBooks {
    pub const ACCEPT: &'static str = "反映する";
    pub const DECLINE: &'static str = "今はしない";
    pub const CHECK_EVERY_MINUTES: u64 = 30;
    pub const FIRST_CHECK_AFTER_SECONDS: u64 = 20;

    pub fn check_every() -> std::time::Duration {
        std::time::Duration::from_secs(
            Self::CHECK_EVERY_MINUTES.saturating_mul(60),
        )
    }

    pub fn first_check_after() -> std::time::Duration {
        std::time::Duration::from_secs(Self::FIRST_CHECK_AFTER_SECONDS)
    }

    pub fn question(store: Store, change: StoreChange) -> String {
        let label = store.label();
        let StoreChange { added, gone } = change;
        match (added, gone) {
            (_, 0) => format!(
                "{label}で新しい本が{added}冊見つかりました。本棚に反映しますか？"
            ),
            (0, _) => format!(
                "{label}の本棚から{gone}冊なくなっていました。本棚に反映しますか？"
            ),
            _ => format!(
                "{label}で新しい本が{added}冊、なくなった本が{gone}冊ありました。本棚に反映しますか？"
            ),
        }
    }
}
