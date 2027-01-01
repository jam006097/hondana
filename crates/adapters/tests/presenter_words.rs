#![allow(clippy::unwrap_used)]

use hondana_adapters::presenter::{StoreWindow, import_message};
use hondana_domain::Store;

#[test]
fn import_message_mentions_skipped_items_only_when_any() {
    assert_eq!(
        import_message(Store::Kindle, 3, 0, 0),
        "Kindleから3冊を取り込みました"
    );
    assert_eq!(
        import_message(Store::Kobo, 3, 0, 2),
        "楽天Koboから3冊を取り込みました（読めなかった2件は飛ばしました）"
    );
    assert_eq!(
        import_message(Store::Kobo, 3, 1, 2),
        "楽天Koboから3冊を取り込みました（ほかにサンプル1冊。初めは隠しています。読めなかった2件は飛ばしました）"
    );
}

#[test]
fn login_window_buttons_and_title_name_the_store() {
    assert_eq!(
        StoreWindow::login_label(Store::Kindle, false),
        "Kindleにログイン"
    );
    assert_eq!(
        StoreWindow::login_label(Store::Kobo, false),
        "楽天Koboにログイン"
    );
    let read = Store::ALL.map(StoreWindow::collect_label);
    assert_eq!(
        read,
        [
            "Kindleから読み込む",
            "楽天Koboから読み込む",
            "hontoから読み込む"
        ]
    );
    assert_eq!(
        StoreWindow::title(Store::Kindle),
        "Kindleにログイン（電子書籍まとめ本棚）"
    );
}

#[test]
fn login_window_notices_name_the_store() {
    assert_eq!(
        StoreWindow::login_needed_notice(Store::Kindle),
        "開いた窓でKindleにログインしてから、もう一度「Kindleから読み込む」を押してください"
    );
    assert_eq!(
        StoreWindow::collecting_notice(Store::Kobo),
        "楽天Koboの本棚を読み込んでいます…"
    );
    assert_eq!(
        StoreWindow::opened_notice(Store::Kindle),
        "開いた窓でKindleにログインし、本棚が出たら「Kindleから読み込む」を押してください"
    );
}

#[test]
fn the_saving_switch_says_when_the_shelf_disappears() {
    use hondana_adapters::presenter::PERSIST_LABEL;
    assert_eq!(
        PERSIST_LABEL,
        "このパソコンに保存する（オフならアプリを閉じると消えます）"
    );
}

#[test]
fn an_empty_shelf_says_how_to_fill_it() {
    use hondana_adapters::presenter::empty_shelf_message;
    assert_eq!(
        empty_shelf_message(false),
        "まだ本がありません。上の「…から読み込む」を押すと、ここに並びます。"
    );
}

#[test]
fn a_search_with_no_match_says_so() {
    use hondana_adapters::presenter::empty_shelf_message;
    assert_eq!(
        empty_shelf_message(true),
        "条件に合う本がありません。検索語や絞り込みを変えるか、「サンプルも表示」があれば押してください。"
    );
}

#[test]
fn notices_look_different_when_something_went_wrong() {
    use hondana_adapters::presenter::Notice;
    let fine = Notice::info("取り込みました");
    let broken = Notice::error("読めませんでした");
    assert_eq!(
        (fine.text(), fine.css_class()),
        ("取り込みました", "notice")
    );
    assert_eq!(
        (broken.text(), broken.css_class()),
        ("読めませんでした", "notice notice-error")
    );
    assert_eq!(Notice::default().text(), "");
    assert_eq!(Notice::default().css_class(), "notice");
}

#[test]
fn clearing_the_shelf_asks_for_a_second_press() {
    use hondana_adapters::presenter::clear_button_label;
    assert_eq!(clear_button_label(false), "本棚を空にする");
    assert_eq!(clear_button_label(true), "もう一度押すと空にします");
}

#[test]
fn the_privacy_line_names_where_the_list_stays() {
    use hondana_adapters::presenter::PRIVACY_LINE;
    assert_eq!(
        PRIVACY_LINE,
        "ストアのログイン情報をアプリは扱いません。本の一覧はこのパソコンの外へ送りません。"
    );
}

#[test]
fn a_notice_knows_whether_it_is_empty_and_whether_it_is_an_error() {
    use hondana_adapters::presenter::Notice;
    let seen = [
        Notice::default(),
        Notice::info("開いています"),
        Notice::error("開けません"),
    ]
    .map(|notice| (notice.is_empty(), notice.is_error()));
    assert_eq!(seen, [(true, false), (false, false), (false, true)]);
}

#[test]
fn the_app_is_called_by_what_it_does() {
    use hondana_adapters::presenter::APP_NAME;
    assert_eq!(APP_NAME, "電子書籍まとめ本棚");
    assert_eq!(
        StoreWindow::reader_title(Store::Kindle),
        "Kindle（電子書籍まとめ本棚）"
    );
    assert_eq!(
        StoreWindow::reader_title(Store::Honto),
        "honto（電子書籍まとめ本棚）"
    );
}

#[test]
fn opening_a_book_says_what_is_happening_so_waiting_does_not_look_broken() {
    assert_eq!(
        StoreWindow::opening_book(Store::Kindle),
        "Kindleで本を開いています…"
    );
    assert_eq!(
        StoreWindow::opening_book(Store::Kobo),
        "楽天Koboで本を開いています。準備に数秒かかることがあります…"
    );
}

#[test]
fn the_tagline_names_every_store() {
    use hondana_adapters::presenter::TAGLINE;
    use hondana_domain::Store;
    for store in Store::ALL {
        assert!(TAGLINE.contains(store.label()), "{store:?}");
    }
}

#[test]
fn screen_words_speak_of_this_computer_not_a_device() {
    use hondana_adapters::presenter::Words;
    for text in [Words::SAVING_ON, Words::SAVING_OFF, Words::SAVE_FAILED] {
        assert!(text.contains("このパソコン"), "{text}");
    }
}

#[test]
fn only_good_news_goes_away_by_itself() {
    use hondana_adapters::presenter::Notice;
    assert!(Notice::info("済み").fades());
    for stays in [
        Notice::default(),
        Notice::guide("次へ"),
        Notice::progress("途中"),
        Notice::error("失敗"),
    ] {
        assert!(!stays.fades(), "{stays:?}");
    }
}

#[test]
fn each_kind_of_notice_has_its_own_sign() {
    use hondana_adapters::presenter::Notice;
    assert_eq!(Notice::info("済み").mark(), "✓");
    assert_eq!(Notice::guide("次へ").mark(), "→");
    assert_eq!(Notice::error("失敗").mark(), "!");
    assert_eq!(Notice::progress("途中").mark(), "");
    assert!(Notice::progress("途中").is_progress());
    assert!(!Notice::info("済み").is_progress());
}

#[test]
fn once_logged_in_the_button_no_longer_asks_for_a_login() {
    let label = StoreWindow::login_label(Store::Kindle, true);
    assert_eq!(label, "公式ページを開く");
}

#[test]
fn news_with_advice_stays_until_it_is_read() {
    use hondana_adapters::presenter::{Refresh, import_notice};
    assert!(import_notice(Store::Kindle, 3, 1, 0).fades());
    assert!(!import_notice(Store::Kindle, 3, 0, 2).fades());
    assert!(Refresh::notice(&[], &[]).fades());
    let kept = Refresh::notice(&[], &[Store::Kobo]);
    assert!(!kept.fades());
    assert!(!kept.is_error());
    assert_eq!(kept.text(), Refresh::summary(&[], &[Store::Kobo]));
}
