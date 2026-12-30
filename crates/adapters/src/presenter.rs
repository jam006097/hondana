use hondana_domain::{Author, Holding, ShelfEntry, SortKey, Store};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct LinkModel {
    pub label: String,
    pub href: String,
    pub css_class: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct BookCardModel {
    pub title: String,
    pub authors: String,
    pub cover_src: Option<String>,
    pub links: Vec<LinkModel>,
}

fn store_class(store: Store) -> &'static str {
    match store {
        Store::Kindle => "badge kindle",
        Store::Kobo => "badge kobo",
    }
}

fn link_model(holding: &Holding) -> LinkModel {
    let store = holding.store();
    let label = match holding.percent_read() {
        Some(percent) => format!("{}で開く（{}%）", store.label(), percent.value()),
        None => format!("{}で開く", store.label()),
    };
    LinkModel {
        label,
        href: holding.open_url().as_str().to_owned(),
        css_class: store_class(store),
    }
}

pub fn card_model(entry: &ShelfEntry) -> BookCardModel {
    BookCardModel {
        title: entry.title().as_str().to_owned(),
        authors: entry
            .authors()
            .iter()
            .map(Author::as_str)
            .collect::<Vec<_>>()
            .join("、"),
        cover_src: entry.cover_url().map(|url| url.as_str().to_owned()),
        links: entry.holdings().iter().map(link_model).collect(),
    }
}

pub fn import_message(store: Store, count: usize, skipped: usize) -> String {
    if skipped == 0 {
        format!("{}から{count}冊を取り込みました", store.label())
    } else {
        format!(
            "{}から{count}冊を取り込みました（読めなかった{skipped}件は飛ばしました）",
            store.label()
        )
    }
}

pub fn counts_text(kindle: usize, kobo: usize, shown: usize) -> String {
    format!("Kindle {kindle}冊・楽天Kobo {kobo}冊・表示 {shown}冊")
}

pub fn sort_from_value(value: &str) -> SortKey {
    if value == "author" {
        SortKey::Author
    } else {
        SortKey::Title
    }
}

pub fn store_from_value(value: &str) -> Option<Store> {
    match value {
        "kindle" => Some(Store::Kindle),
        "kobo" => Some(Store::Kobo),
        _ => None,
    }
}

fn js_string_literal(value: &str) -> String {
    serde_json::to_string(value)
        .unwrap_or_else(|_| String::from("\"\""))
        .replace('\u{2028}', "\\u2028")
        .replace('\u{2029}', "\\u2029")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bookmarklet {
    Kindle,
    Kobo,
}

impl Bookmarklet {
    pub const ALL: [Self; 2] = [Self::Kindle, Self::Kobo];

    fn runner(self) -> &'static str {
        match self {
            Self::Kindle => "hondanaRunKindle",
            Self::Kobo => "hondanaRunKobo",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Kindle => "Kindleの本棚を取り込む",
            Self::Kobo => "楽天Koboの本棚を取り込む",
        }
    }
}

pub fn bookmarklet_program(kind: Bookmarklet, source: &str, app_origin: &str) -> String {
    let origin = js_string_literal(app_origin);
    let runner = kind.runner();
    format!("(()=>{{{source}\n{runner}({origin}, hondanaBrowserEnv());}})()")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StoreWindow;

impl StoreWindow {
    pub fn login_label(store: Store) -> String {
        format!("{}にログイン", store.label())
    }

    pub fn collect_label(store: Store) -> String {
        format!("{}から読み込む", store.label())
    }

    pub fn title(store: Store) -> String {
        format!("{}にログイン（まとめ本棚）", store.label())
    }

    pub fn collecting_notice(store: Store) -> String {
        format!("{}の本棚を読み込んでいます…", store.label())
    }

    pub fn login_needed_notice(store: Store) -> String {
        let label = store.label();
        format!("開いた窓で{label}にログインしてから、もう一度「{label}から読み込む」を押してください")
    }

    pub fn opened_notice(store: Store) -> String {
        let label = store.label();
        format!("開いた窓で{label}にログインし、本棚が出たら「{label}から読み込む」を押してください")
    }
}

pub fn persist_label(desktop: bool) -> &'static str {
    if desktop {
        "このパソコンに保存する（オフならアプリを閉じると消えます）"
    } else {
        "この端末に保存する（オフならタブを閉じると消えます）"
    }
}

pub fn empty_shelf_message(desktop: bool, filtered: bool) -> &'static str {
    match (filtered, desktop) {
        (true, true | false) => "条件に合う本がありません。検索語や絞り込みを変えてください。",
        (false, true) => {
            "まだ本がありません。上の「Kindleから読み込む」か「楽天Koboから読み込む」を押すと、ここに並びます。"
        }
        (false, false) => "まだ本がありません。上の手順でストアの本棚を取り込むと、ここに並びます。",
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

pub fn privacy_line(desktop: bool) -> &'static str {
    if desktop {
        "ストアのログイン情報をアプリは扱いません。本の一覧はこのパソコンの外へ送りません。"
    } else {
        "ストアのログイン情報は預かりません。本の一覧はこのブラウザの外へ送りません。"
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
