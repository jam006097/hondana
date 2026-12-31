#![allow(clippy::unwrap_used)]

use hondana_domain::Store;

#[test]
fn a_quiet_check_asks_before_changing_the_shelf() {
    use hondana_adapters::presenter::NewBooks;
    use hondana_domain::StoreChange;
    assert_eq!(
        NewBooks::question(Store::Kindle, StoreChange { added: 2, gone: 0 }),
        "Kindleで新しい本が2冊見つかりました。本棚に反映しますか？"
    );
    assert_eq!(
        NewBooks::question(Store::Kobo, StoreChange { added: 0, gone: 3 }),
        "楽天Koboの本棚から3冊なくなっていました。本棚に反映しますか？"
    );
    assert_eq!(
        NewBooks::question(Store::Kobo, StoreChange { added: 1, gone: 1 }),
        "楽天Koboで新しい本が1冊、なくなった本が1冊ありました。本棚に反映しますか？"
    );
    assert_eq!(NewBooks::ACCEPT, "反映する");
    assert_eq!(NewBooks::DECLINE, "今はしない");
    assert!(NewBooks::check_every() >= std::time::Duration::from_mins(15));
}

#[test]
fn the_first_quiet_check_waits_until_the_app_has_settled() {
    use hondana_adapters::presenter::NewBooks;
    assert!(
        NewBooks::first_check_after() >= std::time::Duration::from_secs(10)
    );
    assert!(NewBooks::first_check_after() < NewBooks::check_every());
}
