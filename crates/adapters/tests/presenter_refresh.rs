use hondana_adapters::presenter::Refresh;
use hondana_domain::{Store, StoreChange};

const NOTHING: StoreChange = StoreChange { added: 0, gone: 0 };

#[test]
fn the_refresh_button_says_what_it_does() {
    assert_eq!(Refresh::BUTTON, "一覧を更新");
}

#[test]
fn a_refresh_with_no_books_added_or_gone_claims_only_that() {
    assert_eq!(
        Refresh::summary(
            &[(Store::Kindle, NOTHING), (Store::Kobo, NOTHING)],
            &[]
        ),
        "一覧を更新しました。増えた本・なくなった本はありませんでした"
    );
}

#[test]
fn a_refresh_names_only_the_stores_that_changed() {
    let summary = Refresh::summary(
        &[
            (Store::Kindle, StoreChange { added: 2, gone: 1 }),
            (Store::Kobo, NOTHING),
            (Store::Honto, StoreChange { added: 1, gone: 0 }),
        ],
        &[],
    );
    assert_eq!(
        summary,
        "一覧を更新しました（Kindle 新しく2冊・なくなった1冊、honto 新しく1冊）"
    );
}

#[test]
fn a_refresh_that_only_lost_books_says_how_many() {
    assert_eq!(
        Refresh::summary(
            &[(Store::Kobo, StoreChange { added: 0, gone: 3 })],
            &[]
        ),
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
        "Kindle（新しく1冊）・楽天Koboは更新しました。hontoで止まりました。ログインしてください"
    );
}

#[test]
fn a_store_whose_list_had_no_readable_books_is_kept_and_named() {
    let summary = Refresh::summary(
        &[(Store::Kindle, StoreChange { added: 1, gone: 0 })],
        &[Store::Kobo],
    );
    assert_eq!(
        summary,
        "一覧を更新しました（Kindle 新しく1冊）。楽天Koboは一覧から本を読み取れなかったので、本棚の本はそのままにしました。本当に0冊になった時は「楽天Koboから読み込む」で空にできます"
    );
}

#[test]
fn kept_stores_are_named_even_when_nothing_else_changed() {
    assert_eq!(
        Refresh::summary(&[], &[Store::Kindle, Store::Honto]),
        "一覧を更新しました。増えた本・なくなった本はありませんでした。Kindle・hontoは一覧から本を読み取れなかったので、本棚の本はそのままにしました。本当に0冊になった時は、それぞれの「…から読み込む」で空にできます"
    );
}
