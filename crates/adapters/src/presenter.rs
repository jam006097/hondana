use hondana_domain::{Author, Bundle, Grouping, Holding, Percent, ShelfEntry, ShelfGroup, SortKey, Store};

const STACKED_COVERS: usize = 3;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct LinkModel {
    pub label: String,
    pub store_name: &'static str,
    pub href: String,
    pub css_class: &'static str,
    pub kobo_book: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct BookCardModel {
    pub title: String,
    pub authors: String,
    pub cover_src: Option<String>,
    pub progress: Option<String>,
    pub links: Vec<LinkModel>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct StoreCountModel {
    pub label: String,
    pub css_class: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct BundleModel {
    pub key: String,
    pub name: String,
    pub count_label: String,
    pub authors: String,
    pub summary: String,
    pub stores: Vec<StoreCountModel>,
    pub covers: Vec<String>,
    pub cards: Vec<BookCardModel>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ShelfItemModel {
    Book(BookCardModel),
    Bundle(BundleModel),
}

fn store_class(store: Store) -> &'static str {
    match store {
        Store::Kindle => "badge kindle",
        Store::Kobo => "badge kobo",
    }
}

fn link_model(holding: &Holding) -> LinkModel {
    let store = holding.store();
    let label = match (store, holding.percent_read()) {
        (Store::Kindle, Some(percent)) => format!("Kindleで開く（{}%）", percent.value()),
        (Store::Kindle, None) => String::from("Kindleで開く"),
        (Store::Kobo, _) => String::from("楽天Koboで開く"),
    };
    LinkModel {
        label,
        store_name: store.label(),
        kobo_book: (store == Store::Kobo).then(|| holding.item_id().as_str().to_owned()),
        href: holding.open_url().as_str().to_owned(),
        css_class: store_class(store),
    }
}

fn author_names(entry: &ShelfEntry) -> String {
    let names: Vec<&str> = entry.authors().iter().map(Author::as_str).collect();
    names.join("、")
}

fn reading_progress(entry: &ShelfEntry) -> Option<String> {
    let furthest = entry
        .holdings()
        .iter()
        .filter_map(Holding::percent_read)
        .map(Percent::value)
        .max()?;
    Some(format!("{furthest}%"))
}

pub fn card_model(entry: &ShelfEntry) -> BookCardModel {
    BookCardModel {
        title: entry.title().as_str().to_owned(),
        authors: author_names(entry),
        cover_src: entry.cover_url().map(|url| url.as_str().to_owned()),
        progress: reading_progress(entry),
        links: entry.holdings().iter().map(link_model).collect(),
    }
}

fn store_counts(bundle: &Bundle) -> Vec<StoreCountModel> {
    Store::ALL
        .into_iter()
        .map(|store| (store, bundle.count(store)))
        .filter(|(_, count)| *count > 0)
        .map(|(store, count)| StoreCountModel {
            label: format!("{} {count}", store.label()),
            css_class: store_class(store),
        })
        .collect()
}

fn bundle_model(bundle: &Bundle, authors: String) -> ShelfItemModel {
    let count_label = format!("{}冊", bundle.entries().len());
    let summary = if authors.is_empty() {
        count_label.clone()
    } else {
        format!("{count_label}・{authors}")
    };
    let covers = bundle.entries().iter().filter_map(ShelfEntry::cover_url);
    ShelfItemModel::Bundle(BundleModel {
        key: format!("{}\n{authors}", bundle.name()),
        name: bundle.name().to_owned(),
        count_label,
        authors,
        summary,
        stores: store_counts(bundle),
        covers: covers.take(STACKED_COVERS).map(|url| url.as_str().to_owned()).collect(),
        cards: bundle.entries().iter().map(card_model).collect(),
    })
}

pub fn find_bundle<'a>(items: &'a [ShelfItemModel], key: &str) -> Option<&'a BundleModel> {
    items.iter().find_map(|item| match item {
        ShelfItemModel::Bundle(bundle) if bundle.key == key => Some(bundle),
        ShelfItemModel::Bundle(_) | ShelfItemModel::Book(_) => None,
    })
}

pub fn shelf_item_model(group: &ShelfGroup) -> ShelfItemModel {
    match group {
        ShelfGroup::Single(entry) => ShelfItemModel::Book(card_model(entry)),
        ShelfGroup::Series(bundle) => {
            let authors = bundle.entries().first().map_or_else(String::new, author_names);
            bundle_model(bundle, authors)
        }
        ShelfGroup::Author(bundle) => bundle_model(bundle, String::new()),
    }
}

pub fn shown_books(items: &[ShelfItemModel]) -> usize {
    items
        .iter()
        .map(|item| match item {
            ShelfItemModel::Book(_) => 1,
            ShelfItemModel::Bundle(bundle) => bundle.cards.len(),
        })
        .sum()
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

pub const GROUPING_CHOICES: [(&str, &str); 3] = [
    ("series", "シリーズでまとめる"),
    ("author", "作者でまとめる"),
    ("none", "まとめない"),
];

pub fn grouping_from_value(value: &str) -> Grouping {
    match value {
        "author" => Grouping::Author,
        "none" => Grouping::Separate,
        _ => Grouping::Series,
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

    pub const READER_TITLE: &'static str = "楽天Kobo（まとめ本棚）";
    pub const OPENING_BOOK: &'static str = "楽天Koboのリーダーを開いています…";

    pub fn login_to_read_notice(store: Store) -> String {
        format!(
            "開いた窓で{}にログインしてから、もう一度本を押してください",
            store.label()
        )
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
