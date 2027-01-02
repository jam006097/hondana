use hondana_adapters::presenter::{
    UNREADABLE_SAVED_SHELF, cleared_while_reading_notice, kept_store_notice,
};
use hondana_domain::Store;

#[test]
fn a_store_list_with_no_books_says_the_books_were_kept() {
    let kept = kept_store_notice(Store::Kobo, 0);
    assert_eq!(
        kept.text(),
        "楽天Koboの一覧から本を読み取れなかったので、本棚の楽天Koboの本はそのままです"
    );
    assert!(kept.is_error());
    let skipped = kept_store_notice(Store::Kindle, 3);
    assert!(skipped.text().ends_with("そのままです（読めなかった3件）"));
}

#[test]
fn a_list_that_came_after_emptying_says_it_was_left_out() {
    let told = cleared_while_reading_notice(Store::Honto);
    assert_eq!(
        told.text(),
        "本棚を空にしたので、読み込んだhontoの一覧は入れませんでした"
    );
    assert!(!told.is_error());
}

#[test]
fn an_unreadable_saved_shelf_is_told_as_kept_aside() {
    assert!(
        UNREADABLE_SAVED_SHELF
            .starts_with("前に保存した本棚を読めませんでした")
    );
    assert!(UNREADABLE_SAVED_SHELF.contains("消さずに取っておきました"));
}
