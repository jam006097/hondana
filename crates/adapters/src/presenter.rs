use hondana_domain::{
    Author, Bundle, Grouping, Holding, Library, Percent, ShelfEntry, ShelfGroup, SortKey, Store, StoreChange,
};

const STACKED_COVERS: usize = 3;

pub const APP_NAME: &str = "電子書籍まとめ本棚";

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
    pub missing: Option<String>,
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
        Store::Honto => "badge honto",
    }
}

fn link_model(holding: &Holding) -> LinkModel {
    let store = holding.store();
    let label = match (store, holding.percent_read()) {
        (Store::Kindle, Some(percent)) => format!("Kindleで開く（{}%）", percent.value()),
        (Store::Kindle, None) => String::from("Kindleで開く"),
        (Store::Kobo, _) => String::from("楽天Koboで開く"),
        (Store::Honto, _) => String::from("hontoで開く"),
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
            label: format!("{} {count}冊", store.label()),
            css_class: store_class(store),
        })
        .collect()
}

const MISSING_LISTED: usize = 5;
pub const RECENT_ROW_LIMIT: usize = 8;

pub fn recent_row(entries: &[ShelfEntry]) -> Vec<BookCardModel> {
    let mut placed: Vec<&ShelfEntry> = entries.iter().filter(|e| e.recent_rank().is_some()).collect();
    placed.sort_by_key(|e| e.recent_rank());
    placed.into_iter().take(RECENT_ROW_LIMIT).map(card_model).collect()
}

pub fn missing_volumes_text(missing: &[u32]) -> Option<String> {
    if missing.is_empty() {
        return None;
    }
    let listed: Vec<String> = missing.iter().take(MISSING_LISTED).map(u32::to_string).collect();
    let names = listed.join("・");
    Some(if missing.len() > MISSING_LISTED {
        format!("{names}巻など{}冊が抜けています", missing.len())
    } else {
        format!("{names}巻が抜けています")
    })
}

fn bundle_model(bundle: &Bundle, authors: String, missing: Option<String>) -> ShelfItemModel {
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
        missing,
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
            bundle_model(bundle, authors, missing_volumes_text(&bundle.missing_volumes()))
        }
        ShelfGroup::Author(bundle) => bundle_model(bundle, String::new(), None),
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

pub fn counts_text(library: &Library, shown: usize) -> String {
    Store::ALL
        .into_iter()
        .filter(|store| library.count(*store) > 0)
        .map(|store| format!("{} {}冊", store.label(), library.count(store)))
        .chain(std::iter::once(format!("表示 {shown}冊")))
        .collect::<Vec<_>>()
        .join("・")
}

pub const SORT_CHOICES: [(&str, &str); 3] = [("recent", "最近開いた順"), ("title", "書名順"), ("author", "著者順")];

pub fn sort_from_value(value: &str) -> SortKey {
    match value {
        "title" => SortKey::Title,
        "author" => SortKey::Author,
        _ => SortKey::Recent,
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
    Store::ALL.into_iter().find(|store| store_value(*store) == value)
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
    Honto,
}

impl Bookmarklet {
    pub const ALL: [Self; 3] = [Self::Kindle, Self::Kobo, Self::Honto];

    fn runner(self) -> &'static str {
        match self {
            Self::Kindle => "hondanaRunKindle",
            Self::Kobo => "hondanaRunKobo",
            Self::Honto => "hondanaRunHonto",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Kindle => "Kindleの本棚を取り込む",
            Self::Kobo => "楽天Koboの本棚を取り込む",
            Self::Honto => "hontoの本棚を取り込む",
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
        format!("{}にログイン（{APP_NAME}）", store.label())
    }

    pub const READER_TITLE: &'static str = "楽天Kobo（電子書籍まとめ本棚）";
    pub const KINDLE_READER_TITLE: &'static str = "Kindle（電子書籍まとめ本棚）";

    pub fn opening_book(store: Store) -> String {
        match store {
            Store::Kindle => String::from("Kindleで本を開いています…"),
            Store::Kobo => String::from("楽天Koboで本を開いています。準備に数秒かかることがあります…"),
            Store::Honto => String::from("hontoの本棚を開いています…"),
        }
    }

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
        (false, true) => "まだ本がありません。上の「…から読み込む」を押すと、ここに並びます。",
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreFilterModel {
    pub value: &'static str,
    pub label: String,
    pub store: Option<Store>,
}

pub fn store_filters(library: &Library) -> Vec<StoreFilterModel> {
    let all = StoreFilterModel {
        value: "all",
        label: String::from("すべて"),
        store: None,
    };
    let per_store = Store::ALL
        .into_iter()
        .filter(|store| library.count(*store) > 0)
        .map(|store| StoreFilterModel {
            value: store_value(store),
            label: format!("{} {}", store.label(), library.count(store)),
            store: Some(store),
        });
    std::iter::once(all).chain(per_store).collect()
}

fn store_value(store: Store) -> &'static str {
    match store {
        Store::Kindle => "kindle",
        Store::Kobo => "kobo",
        Store::Honto => "honto",
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HelpText {
    pub title: &'static str,
    pub body: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HelpTopic {
    Import,
    Login,
    Grouping,
    StoreFilter,
    OpenBook,
    Saving,
    Clear,
    Privacy,
}

impl HelpTopic {
    pub const ALL: [Self; 8] = [
        Self::Import,
        Self::Login,
        Self::Grouping,
        Self::StoreFilter,
        Self::OpenBook,
        Self::Saving,
        Self::Clear,
        Self::Privacy,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Self::Import => "import",
            Self::Login => "login",
            Self::Grouping => "grouping",
            Self::StoreFilter => "store-filter",
            Self::OpenBook => "open-book",
            Self::Saving => "saving",
            Self::Clear => "clear",
            Self::Privacy => "privacy",
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Import => "読み込み",
            Self::Login => "ログイン",
            Self::Grouping => "まとめ方",
            Self::StoreFilter => "ストアの絞り込み",
            Self::OpenBook => "本の開き方",
            Self::Saving => "保存",
            Self::Clear => "本棚を空にする",
            Self::Privacy => "安心して使えるしくみ",
        }
    }

    pub fn button_label(self) -> String {
        format!("「{}」の説明", self.name())
    }

    pub fn help(self, desktop: bool) -> HelpText {
        HelpText {
            title: self.name(),
            body: self.body(desktop),
        }
    }

    fn body(self, desktop: bool) -> &'static str {
        match (self, desktop) {
            (Self::Import, false) => {
                "ストアの本棚ページで、登録したブックマークを押すだけです。このページに本の一覧が届き、表紙つきで並びます。"
            }
            (Self::Import, true) => {
                "「読み込む」を押すと、ストアの本棚から一覧を読んでここに並べます。新しく本を買ったときも、もう一度押すだけです。"
            }
            (Self::Login, false) => {
                "ストアへのログインは、いつものブラウザで公式ページにご自分でします。このページがログイン情報を見たり預かったりすることはありません。"
            }
            (Self::Login, true) => {
                "初めてのときやログインが切れたときだけ、開いた窓で公式ページにご自分でログインします。ログイン状態はこのパソコンにだけ残ります。"
            }
            (Self::Grouping, _) => {
                "同じシリーズの巻を1つの札にまとめます。札を押すと中の巻が開きます。作者ごとにまとめたり、1冊ずつ並べたりもできます。"
            }
            (Self::StoreFilter, _) => {
                "どのストアの本を出すかを選びます。数字はそのストアで持っている冊数です。両方で持っている本は1枚のカードにまとまります。"
            }
            (Self::OpenBook, false) => {
                "表紙を押すと、ストアの公式リーダーが新しいタブで開きます。両方のストアで持っている本は、下の小さなボタンでストアを選べます。"
            }
            (Self::OpenBook, true) => {
                "表紙を押すと、アプリの中でその本がすぐ開きます。楽天Koboは準備に数秒かかることがあります。両方で持っている本は下のボタンで選べます。"
            }
            (Self::Saving, false) => {
                "オンにすると本の一覧をこのブラウザに保存し、次に開いたときもすぐ並びます。オフにすると保存した一覧を消します。外へは送りません。"
            }
            (Self::Saving, true) => {
                "オンにすると本の一覧をこのパソコンに保存し、次に起動したときもすぐ並びます。オフにすると保存した一覧を消します。外へは送りません。"
            }
            (Self::Clear, _) => {
                "ここに並んでいる一覧を消します。ストアの本や購入には何も起きません。もう一度読み込めば元に戻ります。間違えないよう2回押して消します。"
            }
            (Self::Privacy, false) => {
                "ログイン情報は扱いません。本の一覧はこのブラウザの中だけで使い、どこにも送りません。サーバーもありません。"
            }
            (Self::Privacy, true) => {
                "ログイン情報はアプリが見ることも保存することもありません。本の一覧はこのパソコンの中だけで使い、どこにも送りません。"
            }
        }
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
        std::time::Duration::from_secs(Self::CHECK_EVERY_MINUTES.saturating_mul(60))
    }

    pub fn first_check_after() -> std::time::Duration {
        std::time::Duration::from_secs(Self::FIRST_CHECK_AFTER_SECONDS)
    }

    pub fn question(store: Store, change: StoreChange) -> String {
        let label = store.label();
        let StoreChange { added, gone } = change;
        match (added, gone) {
            (_, 0) => format!("{label}で新しい本が{added}冊見つかりました。本棚に反映しますか？"),
            (0, _) => format!("{label}の本棚から{gone}冊なくなっていました。本棚に反映しますか？"),
            _ => format!("{label}で新しい本が{added}冊、なくなった本が{gone}冊ありました。本棚に反映しますか？"),
        }
    }
}

pub fn refresh_hint(desktop: bool) -> &'static str {
    if desktop {
        "新しく買った本は、アプリを開いている間に自動で確かめ、反映する前にお知らせします。すぐ反映したい時は「読み込む」を押してください。"
    } else {
        "新しく買った本は、もう一度ストアのページでブックマークを押すと加わります。"
    }
}
