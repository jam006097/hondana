use hondana_domain::{Store, StoreChange};

pub fn import_message(store: Store, count: usize, samples: usize, skipped: usize) -> String {
    let remarks: Vec<String> = [
        (samples > 0).then(|| format!("ほかにサンプル{samples}冊。初めは隠しています")),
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
    pub const INSTALLING: &'static str = "更新しています。終わるとアプリが再起動します…";

    pub fn available(version: &str) -> String {
        format!("新しい版（{version}）があります")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Refresh;

impl Refresh {
    pub const BUTTON: &'static str = "一覧を更新";

    pub fn summary(changes: &[(Store, StoreChange)], kept: &[Store]) -> String {
        let named: Vec<String> = changes
            .iter()
            .filter_map(|(store, change)| change_text(*change).map(|text| format!("{} {text}", store.label())))
            .collect();
        let done = if named.is_empty() {
            String::from("一覧を更新しました。増えた本・なくなった本はありませんでした")
        } else {
            format!("一覧を更新しました（{}）", named.join("、"))
        };
        match kept {
            [] => done,
            [only] => format!(
                "{done}。{}は一覧から本を読み取れなかったので、本棚の本はそのままにしました。本当に0冊になった時は「{}」で空にできます",
                only.label(),
                crate::presenter::StoreWindow::collect_label(*only)
            ),
            many => format!(
                "{done}。{}は一覧から本を読み取れなかったので、本棚の本はそのままにしました。本当に0冊になった時は、それぞれの「…から読み込む」で空にできます",
                labels(many)
            ),
        }
    }

    pub fn stopped(store: Store, reason: &str, done: &[(Store, StoreChange)]) -> String {
        let label = store.label();
        if done.is_empty() {
            return format!("{label}で止まりました。{reason}");
        }
        let updated: Vec<String> = done
            .iter()
            .map(|(updated, change)| {
                change_text(*change).map_or_else(
                    || updated.label().to_owned(),
                    |text| format!("{}（{text}）", updated.label()),
                )
            })
            .collect();
        format!("{}は更新しました。{label}で止まりました。{reason}", updated.join("・"))
    }
}

fn labels(stores: &[Store]) -> String {
    stores.iter().map(|store| store.label()).collect::<Vec<_>>().join("・")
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
