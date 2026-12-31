use hondana_adapters::presenter::Refresh;
use hondana_domain::{Store, StoreChange};

const NOTHING: StoreChange = StoreChange { added: 0, gone: 0 };

#[test]
fn the_refresh_button_says_what_it_does() {
    assert_eq!(Refresh::BUTTON, "一覧を更新");
}

#[test]
fn a_refresh_with_no_books_added_or_gone_says_so_without_claiming_nothing_moved() {
    assert_eq!(
        Refresh::summary(&[(Store::Kindle, NOTHING), (Store::Kobo, NOTHING)]),
        "一覧を更新しました。増えた本・なくなった本はありませんでした"
    );
}

#[test]
fn a_refresh_names_only_the_stores_that_changed() {
    let summary = Refresh::summary(&[
        (Store::Kindle, StoreChange { added: 2, gone: 1 }),
        (Store::Kobo, NOTHING),
        (Store::Honto, StoreChange { added: 1, gone: 0 }),
    ]);
    assert_eq!(
        summary,
        "一覧を更新しました（Kindle 新しく2冊・なくなった1冊、honto 新しく1冊）"
    );
}

#[test]
fn a_refresh_that_only_lost_books_says_how_many() {
    assert_eq!(
        Refresh::summary(&[(Store::Kobo, StoreChange { added: 0, gone: 3 })]),
        "一覧を更新しました（楽天Kobo なくなった3冊）"
    );
}

#[test]
fn a_refresh_that_stops_at_the_first_store_names_it_and_keeps_the_reason() {
    assert_eq!(
        Refresh::stopped(Store::Kindle, "JSONとして読めませんでした", &[]),
        "Kindleで止まりました。JSONとして読めませんでした"
    );
}

#[test]
fn a_refresh_that_stops_partway_says_which_stores_were_already_updated() {
    let done = [
        (Store::Kindle, StoreChange { added: 1, gone: 0 }),
        (Store::Kobo, NOTHING),
    ];
    assert_eq!(
        Refresh::stopped(Store::Honto, "ログインしてください", &done),
        "Kindle・楽天Koboは更新しました。hontoで止まりました。ログインしてください"
    );
}

#[test]
fn an_empty_list_is_not_taken_as_every_book_gone() {
    assert_eq!(
        Refresh::empty_list(Store::Kobo),
        "楽天Koboの一覧が空で届いたので、本棚の楽天Koboの本はそのままにしました。ストアの本棚ページで本が見えるか確かめてください"
    );
}
