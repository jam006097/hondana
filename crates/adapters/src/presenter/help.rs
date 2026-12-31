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
    Samples,
    OpenBook,
    Saving,
    Clear,
    Privacy,
}

impl HelpTopic {
    pub const ALL: [Self; 9] = [
        Self::Import,
        Self::Login,
        Self::Grouping,
        Self::StoreFilter,
        Self::Samples,
        Self::OpenBook,
        Self::Saving,
        Self::Clear,
        Self::Privacy,
    ];

    pub fn chip_label(self) -> Option<&'static str> {
        match self {
            Self::Login => Some("ログインについて"),
            Self::Privacy => Some("安心して使えるしくみ"),
            Self::Import
            | Self::Grouping
            | Self::StoreFilter
            | Self::Samples
            | Self::OpenBook
            | Self::Saving
            | Self::Clear => None,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Import => "import",
            Self::Login => "login",
            Self::Grouping => "grouping",
            Self::StoreFilter => "store-filter",
            Self::Samples => "samples",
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
            Self::Samples => "サンプル",
            Self::OpenBook => "本の開き方",
            Self::Saving => "保存",
            Self::Clear => "本棚を空にする",
            Self::Privacy => "安心して使えるしくみ",
        }
    }

    pub fn button_label(self) -> String {
        format!("「{}」の説明", self.name())
    }

    pub fn help(self) -> HelpText {
        HelpText {
            title: self.name(),
            body: self.body(),
        }
    }

    fn body(self) -> &'static str {
        match self {
            Self::Import => {
                "「読み込む」を押すと、ストアの本棚から一覧を読んでここに並べます。新しく本を買ったときは、本棚の「一覧を更新」を押すと全部のストアをまとめて読み直します。"
            }
            Self::Login => {
                "初めてのときやログインが切れたときだけ、開いた窓で公式ページにご自分でログインします。ログイン状態はこのパソコンにだけ残ります。"
            }
            Self::Grouping => {
                "同じシリーズの巻を1つの札にまとめます。札を押すと中の巻が開きます。作者ごとにまとめたり、1冊ずつ並べたりもできます。"
            }
            Self::StoreFilter => {
                "どのストアの本を出すかを選びます。数字はそのストアで持っている冊数です。両方で持っている本は1枚のカードにまとまります。"
            }
            Self::Samples => {
                "試し読みや期間限定無料の本は、初めは隠しています。押すと本棚に出ます。同じ本を買っていれば、買った本だけを出します。"
            }
            Self::OpenBook => {
                "表紙を押すと、アプリの中でその本がすぐ開き、本棚の先頭に来ます。楽天Koboとhontoは準備に数秒かかることがあります。両方で持っている本は下のボタンで選べます。"
            }
            Self::Saving => {
                "オンにすると本の一覧をこのパソコンに保存し、次に起動したときもすぐ並びます。オフにすると保存した一覧を消します。外へは送りません。"
            }
            Self::Clear => {
                "ここに並んでいる一覧を消します。ストアの本や購入には何も起きません。もう一度読み込めば元に戻ります。間違えないよう2回押して消します。"
            }
            Self::Privacy => {
                "ログイン情報はアプリが見ることも保存することもありません。本の一覧はこのパソコンの中だけで使い、どこにも送りません。"
            }
        }
    }
}
