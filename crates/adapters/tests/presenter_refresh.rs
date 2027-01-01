use hondana_adapters::presenter::{LoginState, Refresh, RefreshReport};
use hondana_domain::{Store, StoreChange};

const NOTHING: StoreChange = StoreChange { added: 0, gone: 0 };

#[test]
fn the_refresh_button_says_what_it_does() {
    assert_eq!(Refresh::BUTTON, "一覧を更新");
}

#[test]
fn a_refresh_with_no_books_added_or_gone_names_each_store_it_read() {
    assert_eq!(
        Refresh::summary(
            &[(Store::Kindle, NOTHING), (Store::Kobo, NOTHING)],
            &[]
        ),
        "一覧を更新しました（Kindle 増減なし、楽天Kobo 増減なし）"
    );
}

#[test]
fn a_refresh_names_every_store_it_read() {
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
        "一覧を更新しました（Kindle 新しく2冊・なくなった1冊、楽天Kobo 増減なし、honto 新しく1冊）"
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
        "一覧を更新しました（本の増減はありません）。Kindle・hontoは一覧から本を読み取れなかったので、本棚の本はそのままにしました。本当に0冊になった時は、それぞれの「…から読み込む」で空にできます"
    );
}

fn report() -> RefreshReport {
    RefreshReport::default()
}

#[test]
fn every_store_on_the_shelf_is_read_whatever_its_login() {
    let plan = Refresh::plan(&[Store::Kobo], |_| LoginState::SignedOut);
    assert_eq!(plan.read, [Store::Kobo]);
    assert_eq!(plan.unsure, []);
}

#[test]
fn a_signed_in_store_with_no_books_is_read_too() {
    let plan = Refresh::plan(&[Store::Kobo], |store| match store {
        Store::Kindle => LoginState::SignedIn,
        Store::Kobo | Store::Honto => LoginState::SignedOut,
    });
    assert_eq!(plan.read, [Store::Kindle, Store::Kobo]);
}

#[test]
fn a_store_with_no_books_whose_login_is_unsure_is_named_not_read() {
    let plan = Refresh::plan(&[Store::Honto], |store| match store {
        Store::Kindle => LoginState::Checking,
        Store::Kobo => LoginState::Unknown,
        Store::Honto => LoginState::Refused,
    });
    assert_eq!(plan.read, [Store::Honto]);
    assert_eq!(plan.unsure, [Store::Kindle, Store::Kobo]);
}

#[test]
fn a_signed_out_store_with_no_books_is_left_out() {
    for state in [LoginState::SignedOut, LoginState::Refused] {
        let plan = Refresh::plan(&[], |_| state);
        assert_eq!(plan.read, []);
        assert_eq!(plan.unsure, []);
        assert_eq!(plan.left_out, Store::ALL);
    }
}

fn logins() -> Vec<[LoginState; 3]> {
    let mut found = Vec::new();
    for a in LoginState::ALL {
        for b in LoginState::ALL {
            for c in LoginState::ALL {
                found.push([a, b, c]);
            }
        }
    }
    found
}

fn shelves() -> Vec<Vec<Store>> {
    (0_u8..8)
        .map(|mask| {
            Store::ALL
                .into_iter()
                .zip([1_u8, 2, 4])
                .filter(|(_, bit)| mask & bit != 0)
                .map(|(store, _)| store)
                .collect()
        })
        .collect()
}

#[test]
fn every_store_is_planned_exactly_once_whatever_the_state() {
    for shelf in shelves() {
        for states in logins() {
            let login = |store: Store| {
                let at = Store::ALL.iter().position(|s| *s == store);
                states[at.unwrap_or_default()]
            };
            let plan = Refresh::plan(&shelf, login);
            let mut planned: Vec<Store> =
                [plan.read, plan.unsure, plan.left_out].concat();
            planned.sort_unstable();
            assert_eq!(planned, Store::ALL, "{shelf:?} {states:?}");
        }
    }
}

#[test]
fn a_report_names_the_stores_that_failed_after_the_rest() {
    let done = RefreshReport {
        changes: vec![(Store::Kindle, StoreChange { added: 1, gone: 0 })],
        failed: vec![(Store::Kobo, String::from("ログインしてください"))],
        ..report()
    };
    assert_eq!(
        Refresh::report_text(&done),
        "一覧を更新しました（Kindle 新しく1冊）。楽天Koboは読めませんでした（ログインしてください）"
    );
    assert!(!Refresh::report(&done).fades());
}

#[test]
fn a_report_names_the_stores_it_did_not_read() {
    let done = RefreshReport {
        changes: vec![(Store::Kobo, NOTHING)],
        unsure: vec![Store::Kindle, Store::Honto],
        ..report()
    };
    assert_eq!(
        Refresh::report_text(&done),
        "一覧を更新しました（楽天Kobo 増減なし）。Kindle・hontoはログインを確かめられていないので、読みませんでした。ログイン済みと出てから、もう一度押してください"
    );
}

#[test]
fn a_report_with_only_changes_is_the_summary_and_fades() {
    let done = RefreshReport {
        changes: vec![(Store::Kobo, NOTHING)],
        ..report()
    };
    assert_eq!(
        Refresh::report_text(&done),
        Refresh::summary(&done.changes, &[])
    );
    assert!(Refresh::report(&done).fades());
    let kept = RefreshReport {
        kept: vec![Store::Kindle],
        ..report()
    };
    assert_eq!(
        Refresh::report(&kept).text(),
        Refresh::summary(&[], &[Store::Kindle])
    );
}

#[test]
fn a_report_where_every_store_failed_does_not_claim_an_update() {
    let done = RefreshReport {
        failed: vec![(Store::Kindle, String::from("ログインしてください"))],
        ..report()
    };
    assert_eq!(
        Refresh::report_text(&done),
        "一覧を更新できませんでした。Kindleは読めませんでした（ログインしてください）"
    );
}

#[test]
fn a_store_change_is_put_in_words() {
    let one = StoreChange { added: 1, gone: 0 };
    assert_eq!(
        Refresh::change_words(Store::Kindle, one),
        "Kindle 新しく1冊"
    );
    assert_eq!(
        Refresh::change_words(Store::Honto, NOTHING),
        "honto 増減なし"
    );
}

#[test]
fn a_report_that_left_a_store_alone_stays_on_screen() {
    let kept = RefreshReport {
        kept: vec![Store::Kindle],
        ..report()
    };
    let unsure = RefreshReport {
        unsure: vec![Store::Honto],
        ..report()
    };
    assert!(!Refresh::report(&kept).fades());
    assert!(!Refresh::report(&unsure).fades());
}
