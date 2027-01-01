#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HelpText {
    pub title: &'static str,
    pub body: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct HelpTopic {
    key: &'static str,
    name: &'static str,
    chip: Option<&'static str>,
    body: &'static str,
}

impl HelpTopic {
    pub const IMPORT: Self = Self {
        key: "import",
        name: "読み込み",
        chip: None,
        body: "「読み込む」を押すと、ストアの本棚から一覧を読んでここに並べます。新しく本を買ったときは、本棚の「一覧を更新」を押すと全部のストアをまとめて読み直します。",
    };

    pub const LOGIN: Self = Self {
        key: "login",
        name: "ログイン",
        chip: Some("ログインについて"),
        body: "初めてのときやログインが切れたときだけ、開いた窓で公式ページにご自分でログインします。「ログイン済み」と出ていれば、そのまま読み込めます。ログイン状態はこのパソコンにだけ残ります。",
    };

    pub const GROUPING: Self = Self {
        key: "grouping",
        name: "まとめ方",
        chip: None,
        body: "同じシリーズの巻を1つの札にまとめます。札を押すと中の巻が開きます。作者ごとにまとめたり、1冊ずつ並べたりもできます。",
    };

    pub const STORE_FILTER: Self = Self {
        key: "store-filter",
        name: "ストアの絞り込み",
        chip: None,
        body: "どのストアの本を出すかを選びます。数字はそのストアで持っている冊数です。両方で持っている本は1枚のカードにまとまります。",
    };

    pub const SAMPLES: Self = Self {
        key: "samples",
        name: "サンプル",
        chip: None,
        body: "試し読みや期間限定無料の本は、初めは隠しています。押すと本棚に出ます。同じ本を買っていれば、買った本だけを出します。",
    };

    pub const REFRESH: Self = Self {
        key: "refresh",
        name: "一覧を更新",
        chip: None,
        body: "新しく買った本や、別の端末で読んだ順番を本棚に反映します。本棚にある全部のストアを読み直します。アプリが勝手に本の一覧を読み直すことはありません。",
    };

    pub const OPEN_BOOK: Self = Self {
        key: "open-book",
        name: "本の開き方",
        chip: None,
        body: "表紙を押すと、アプリの中でその本がすぐ開き、本棚の先頭に来ます。楽天Koboとhontoは準備に数秒かかることがあります。両方で持っている本は下のボタンで選べます。矢印キーで本を選び、returnで開けます。⌘Fで検索に移ります。",
    };

    pub const SAVING: Self = Self {
        key: "saving",
        name: "保存",
        chip: None,
        body: "オンにすると本の一覧をこのパソコンに保存し、次に起動したときもすぐ並びます。オフにすると保存した一覧を消します。外へは送りません。",
    };

    pub const CLEAR: Self = Self {
        key: "clear",
        name: "本棚を空にする",
        chip: None,
        body: "ここに並んでいる一覧を消します。ストアの本や購入には何も起きません。もう一度読み込めば元に戻ります。間違えないよう2回押して消します。",
    };

    pub const UPDATE: Self = Self {
        key: "update",
        name: "最新バージョンの確認",
        chip: None,
        body: "新しい版は、起動したときと、このボタンか「Help」メニューから確かめたときに調べます。あれば「更新して再起動」で新しくできます。本の一覧や設定はそのまま残ります。",
    };

    pub const PRIVACY: Self = Self {
        key: "privacy",
        name: "安心して使えるしくみ",
        chip: Some("安心して使えるしくみ"),
        body: "ログイン情報はアプリが見ることも保存することもありません。本の一覧はこのパソコンの中だけで使い、どこにも送りません。",
    };

    pub const ALL: [Self; 11] = [
        Self::IMPORT,
        Self::LOGIN,
        Self::GROUPING,
        Self::STORE_FILTER,
        Self::SAMPLES,
        Self::REFRESH,
        Self::OPEN_BOOK,
        Self::SAVING,
        Self::CLEAR,
        Self::UPDATE,
        Self::PRIVACY,
    ];

    pub fn chip_label(self) -> Option<&'static str> {
        self.chip
    }

    pub fn key(self) -> &'static str {
        self.key
    }

    pub fn button_label(self) -> String {
        format!("「{}」の説明", self.name)
    }

    pub fn help(self) -> HelpText {
        HelpText {
            title: self.name,
            body: self.body,
        }
    }
}
