use hondana_domain::Store;

pub const APP_NAME: &str = "電子書籍まとめ本棚";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StoreWindow;

impl StoreWindow {
    pub const WINDOW_CLOSED: &str = "ログインの窓が閉じられました";

    pub fn login_label(store: Store, signed_in: bool) -> String {
        if signed_in {
            String::from("公式ページを開く")
        } else {
            format!("{}にログイン", store.label())
        }
    }

    pub fn collect_label(store: Store) -> String {
        format!("{}から読み込む", store.label())
    }

    pub fn title(store: Store) -> String {
        format!("{}にログイン（{APP_NAME}）", store.label())
    }

    pub fn reader_title(store: Store) -> String {
        format!("{}（{APP_NAME}）", store.label())
    }

    pub fn opening_book(store: Store) -> String {
        String::from(store_words(store).opening)
    }

    pub fn login_to_read_notice(store: Store) -> String {
        format!(
            "開いた窓で{}にログインしてください。ログインが済むと、この本が開きます",
            store.label()
        )
    }

    pub fn collecting_notice(store: Store) -> String {
        format!("{}の本棚を読み込んでいます…", store.label())
    }

    pub fn login_needed_notice(store: Store) -> String {
        let label = store.label();
        format!(
            "開いた窓で{label}にログインしてから、もう一度「{label}から読み込む」を押してください"
        )
    }

    pub fn opened_notice(store: Store) -> String {
        let label = store.label();
        format!(
            "開いた窓で{label}にログインし、本棚が出たら「{label}から読み込む」を押してください"
        )
    }
}

pub const PERSIST_LABEL: &str =
    "このパソコンに保存する（オフならアプリを閉じると消えます）";

pub const TAGLINE: &str = "Kindle・楽天Kobo・hontoの本を、ひとつの本棚に。";

pub const PRIVACY_LINE: &str = "ストアのログイン情報をアプリは扱いません。本の一覧はこのパソコンの外へ送りません。";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Words;

impl Words {
    pub const IMPORT_HEADING: &'static str = "本棚を読み込む";
    pub const FIRST_STEPS: [&'static str; 3] = [
        "使っているストアの「…にログイン」を押し、開いた公式ページでログイン",
        "この窓に戻って、「…から読み込む」を押す",
        "下の本棚に、持っている本が並びます",
    ];
    pub const LOGIN_IS_YOURS: &'static str = "ログインで入力した内容を、このアプリが見たり保存したりすることはありません。ログイン状態は普通のブラウザと同じく、このパソコンの中だけに残ります。";
    pub const IMPORT_FAILED: &'static str = "取り込めませんでした";
    pub const NO_REPLY: &'static str = "アプリから返事がありませんでした";
    pub const SHELF_HEADING: &'static str = "本棚";
    pub const SEARCH_LABEL: &'static str = "書名・著者で探す";
    pub const STORE_FILTER_LABEL: &'static str = "ストアで絞り込む";
    pub const GROUPING_LABEL: &'static str = "まとめ方";
    pub const SORT_LABEL: &'static str = "並べ替え";
    pub const RECENT_HEADING: &'static str = "最近開いた本";
    pub const ALL_BOOKS_HEADING: &'static str = "すべての本";
    pub const BACK_TO_SHELF: &'static str = "‹ 本棚に戻る";
    pub const CLOSE: &'static str = "閉じる";
    pub const CLOSE_MARK: &'static str = "✕";
    pub const CLOSE_ARRIVALS: &'static str = "新しく入った本の列を閉じる";
    pub const SETTINGS_HEADING: &'static str = "設定";
    pub const SAVING_ON: &'static str = "このパソコンに保存します";
    pub const SAVING_OFF: &'static str = "このパソコンの保存データを消しました";
    pub const SAVE_FAILED: &'static str = "このパソコンに保存できませんでした";
    pub const SETTING_FAILED: &'static str = "設定を変えられませんでした";
    pub const CLEARED: &'static str = "本棚を空にしました";
    pub const TAKE_OUT: &'static str = "選んだ本をシリーズから外す";
    pub const SPLIT_OFF: &'static str = "選んだ本を別のシリーズに分ける";
    pub const JOIN_PROMPT: &'static str = "ほかの本をこのシリーズに入れる";
    pub const UNDO_HAND: &'static str = "このシリーズのまとめ方を元に戻す";
    pub const RESET_HAND: &'static str = "手で直したまとめ方をすべて元に戻す";
    pub const HAND_CHANGED: &'static str =
        "まとめ方を直しました。シリーズの「元に戻す」で戻せます";
    pub const HAND_UNDONE: &'static str = "まとめ方を元に戻しました";
    pub const PICK_FIRST: &'static str = "先に本を選んでください";
    pub const EDIT_SHELF_GROUPING: &'static str = "シリーズを作る";
    pub const MAKE_SERIES: &'static str = "選んだ本を1つのシリーズにまとめる";
    pub const SERIES_NAME: &'static str = "シリーズの名前";
    pub const PICK_TWO: &'static str = "2つ以上選んでください";
    pub const NAME_FIRST: &'static str = "シリーズの名前を入れてください";
    pub const STOP_PICKING: &'static str = "やめる";
    pub const CLEAR_FAILED: &'static str = "消せませんでした";
    pub const TRADEMARKS: &'static str = "KindleはAmazon.com, Inc.またはその関連会社の商標です。楽天Koboは楽天グループ株式会社の商標です。このアプリは各社と関係ありません。";
    pub const LICENSES_LINK: &'static str =
        "使っているオープンソースのライセンス";
}

pub(super) struct StoreWords {
    pub(super) badge: &'static str,
    pub(super) opening: &'static str,
}

pub(super) const fn store_words(store: Store) -> StoreWords {
    match store {
        Store::Kindle => StoreWords {
            badge: "badge kindle",
            opening: "Kindleで本を開いています…",
        },
        Store::Kobo => StoreWords {
            badge: "badge kobo",
            opening: "楽天Koboで本を開いています。準備に数秒かかることがあります…",
        },
        Store::Honto => StoreWords {
            badge: "badge honto",
            opening: "hontoで本を開いています。準備に数秒かかることがあります…",
        },
    }
}
