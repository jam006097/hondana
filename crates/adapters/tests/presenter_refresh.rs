use hondana_adapters::presenter::Refresh;
use hondana_domain::{Store, StoreChange};

const NOTHING: StoreChange = StoreChange { added: 0, gone: 0 };

#[test]
fn the_refresh_button_says_what_it_does() {
    assert_eq!(Refresh::BUTTON, "一覧を更新");
}

#[test]
fn a_refresh_with_no_change_says_so() {
    assert_eq!(
        Refresh::summary(&[(Store::Kindle, NOTHING), (Store::Kobo, NOTHING)]),
        "一覧を更新しました。変わりはありませんでした"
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
