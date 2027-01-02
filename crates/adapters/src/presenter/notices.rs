use hondana_domain::{Store, StoreChange};

use super::logins::LoginState;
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

pub const UNREADABLE_SAVED_SHELF: &str = "前に保存した本棚を読めませんでした。このパソコンの中に消さずに取っておきました。本棚は、もう一度「…から読み込む」を押すと並びます";

pub fn kept_store_notice(store: Store, skipped: usize) -> Notice {
    let label = store.label();
    let gap = if skipped == 0 {
        String::new()
    } else {
        format!("（読めなかった{skipped}件）")
    };
    Notice::error(format!(
        "{label}の一覧から本を読み取れなかったので、本棚の{label}の本はそのままです{gap}"
    ))
}

pub fn cleared_while_reading_notice(store: Store) -> Notice {
    Notice::guide(format!(
        "本棚を空にしたので、読み込んだ{}の一覧は入れませんでした",
        store.label()
    ))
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
const NOT_REFRESHED: &str = "一覧を更新できませんでした";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RefreshPlan {
    pub read: Vec<Store>,
    pub unsure: Vec<Store>,
    pub left_out: Vec<Store>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RefreshReport {
    pub changes: Vec<(Store, StoreChange)>,
    pub kept: Vec<Store>,
    pub unsure: Vec<Store>,
    pub failed: Vec<(Store, String)>,
}

impl Refresh {
    pub const BUTTON: &'static str = "一覧を更新";
    pub const DONE: &'static str = "一覧を更新しました";
    pub const STOPPED: &'static str = "で止まりました";

    pub fn plan(
        on_shelf: &[Store],
        login: impl Fn(Store) -> LoginState,
    ) -> RefreshPlan {
        let mut plan = RefreshPlan::default();
        for store in Store::ALL {
            let planned = match (on_shelf.contains(&store), login(store)) {
                (true, _) | (false, LoginState::SignedIn) => &mut plan.read,
                (false, LoginState::Checking | LoginState::Unknown) => {
                    &mut plan.unsure
                }
                (false, LoginState::SignedOut | LoginState::Refused) => {
                    &mut plan.left_out
                }
            };
            planned.push(store);
        }
        plan
    }

    pub fn change_words(store: Store, change: StoreChange) -> String {
        let told = change_text(change);
        format!("{} {}", store.label(), told.as_deref().unwrap_or(NO_CHANGE))
    }

    pub fn report(report: &RefreshReport) -> Notice {
        let text = Self::report_text(report);
        if !report.failed.is_empty() {
            Notice::error(text)
        } else if report.kept.is_empty() && report.unsure.is_empty() {
            Notice::info(text)
        } else {
            Notice::guide(text)
        }
    }

    pub fn report_text(report: &RefreshReport) -> String {
        let failed: Vec<String> = report
            .failed
            .iter()
            .map(|(store, why)| {
                format!("。{}は読めませんでした（{why}）", store.label())
            })
            .collect();
        let nothing_read = report.changes.is_empty() && report.kept.is_empty();
        let done = if nothing_read && !report.failed.is_empty() {
            String::from(NOT_REFRESHED)
        } else {
            Self::summary(&report.changes, &report.kept)
        };
        [done, unsure_text(&report.unsure), failed.concat()].concat()
    }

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
            .map(|(store, change)| Self::change_words(*store, *change))
            .collect();
        let done = if named.is_empty() {
            format!("{}（本の増減はありません）", Self::DONE)
        } else {
            format!("{}（{}）", Self::DONE, named.join("、"))
        };
        [done, kept_text(kept)].concat()
    }
}

fn unsure_text(unsure: &[Store]) -> String {
    if unsure.is_empty() {
        return String::new();
    }
    let labels: Vec<&str> = unsure.iter().map(|store| store.label()).collect();
    format!(
        "。{}はログインを確かめられていないので、読みませんでした。ログイン済みと出てから、もう一度押してください",
        labels.join("・")
    )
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
