use hondana_domain::{Store, StoreChange};

use super::wording::StoreWindow;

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

pub fn import_notice(
    store: Store,
    count: usize,
    samples: usize,
    skipped: usize,
) -> Notice {
    let text = import_message(store, count, samples, skipped);
    if skipped == 0 {
        Notice::info(text)
    } else {
        Notice::guide(text)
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
    Guide,
    Progress,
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

    pub fn guide(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            tone: Tone::Guide,
        }
    }

    pub fn progress(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            tone: Tone::Progress,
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

    pub fn is_progress(&self) -> bool {
        self.tone == Tone::Progress
    }

    pub fn fades(&self) -> bool {
        self.tone == Tone::Info && !self.is_empty()
    }

    pub fn mark(&self) -> &'static str {
        match self.tone {
            Tone::Info => "✓",
            Tone::Guide => "→",
            Tone::Progress => "",
            Tone::Error => "!",
        }
    }

    pub fn css_class(&self) -> &'static str {
        match self.tone {
            Tone::Info | Tone::Guide | Tone::Progress => "notice",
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
    pub const CHECK_BUTTON: &'static str = "最新バージョンを確認";
    pub const MENU_ITEM: &'static str = "最新バージョンを確認…";
    pub const CHECKING: &'static str = "新しい版があるか確かめています…";
    pub const LATEST: &'static str = "お使いの版が最新です";
    pub const INSTALLING: &'static str =
        "更新しています。終わるとアプリが再起動します…";

    pub fn available(version: &str) -> String {
        format!("新しい版（{version}）があります")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Refresh;

const NO_CHANGE: &str = "増減なし";

impl Refresh {
    pub const BUTTON: &'static str = "一覧を更新";
    pub const DONE: &'static str = "一覧を更新しました";
    pub const STOPPED: &'static str = "で止まりました";

    pub fn notice(changes: &[(Store, StoreChange)], kept: &[Store]) -> Notice {
        let text = Self::summary(changes, kept);
        if kept.is_empty() {
            Notice::info(text)
        } else {
            Notice::guide(text)
        }
    }

    pub fn summary(changes: &[(Store, StoreChange)], kept: &[Store]) -> String {
        let named: Vec<String> = changes
            .iter()
            .map(|(store, change)| {
                let text = change_text(*change);
                let told = text.as_deref().unwrap_or(NO_CHANGE);
                format!("{} {told}", store.label())
            })
            .collect();
        let done = if named.is_empty() {
            format!("{}（本の増減はありません）", Self::DONE)
        } else {
            format!("{}（{}）", Self::DONE, named.join("、"))
        };
        [done, kept_text(kept)].concat()
    }

    pub fn stopped(
        store: Store,
        reason: &str,
        done: &[(Store, StoreChange)],
    ) -> String {
        let stopped = format!("{}{}。{reason}", store.label(), Self::STOPPED);
        if done.is_empty() {
            return stopped;
        }
        let updated: Vec<String> = done.iter().map(updated_text).collect();
        format!("{}は更新しました。{stopped}", updated.join("・"))
    }
}

fn updated_text((store, change): &(Store, StoreChange)) -> String {
    let label = store.label();
    change_text(*change)
        .map_or_else(|| label.to_owned(), |text| format!("{label}（{text}）"))
}

fn kept_text(kept: &[Store]) -> String {
    let how_to_empty = match kept {
        [] => return String::new(),
        [only] => format!("「{}」", StoreWindow::collect_label(*only)),
        _ => String::from("、それぞれの「…から読み込む」"),
    };
    let labels: Vec<&str> = kept.iter().map(|store| store.label()).collect();
    format!(
        "。{}は一覧から本を読み取れなかったので、本棚の本はそのままにしました。本当に0冊になった時は{how_to_empty}で空にできます",
        labels.join("・")
    )
}

fn change_text(change: StoreChange) -> Option<String> {
    let StoreChange { added, gone } = change;
    let parts: Vec<String> = [(added, "新しく"), (gone, "なくなった")]
        .into_iter()
        .filter(|(count, _)| *count > 0)
        .map(|(count, word)| format!("{word}{count}冊"))
        .collect();
    (!parts.is_empty()).then(|| parts.join("・"))
}
