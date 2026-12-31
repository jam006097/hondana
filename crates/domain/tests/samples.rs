#![allow(clippy::unwrap_used)]

use hondana_domain::{Holding, Library, Store, StoreChange, ViewQuery};
use hondana_testkit::{kindle, kobo};

fn library_of(store: Store, holdings: Vec<Holding>) -> Library {
    let mut library = Library::default();
    library.replace_store(store, holdings);
    library
}

fn titles(library: &Library, show_samples: bool) -> Vec<String> {
    let query = ViewQuery {
        show_samples,
        ..ViewQuery::default()
    };
    library
        .view(&query)
        .iter()
        .map(|entry| entry.title().as_str().to_owned())
        .collect()
}

#[test]
fn samples_stay_hidden_until_asked_for() {
    let library = library_of(
        Store::Kobo,
        vec![
            kobo("a", "買った本").recent(1).build().unwrap(),
            kobo("b", "見本の本").sample().recent(0).build().unwrap(),
        ],
    );
    assert!(!ViewQuery::default().show_samples);
    assert_eq!(titles(&library, false), ["買った本"]);
    assert_eq!(titles(&library, true), ["見本の本", "買った本"]);
}

#[test]
fn trial_marks_in_the_title_make_a_sample() {
    for title in [
        "架空の漫画【期間限定無料】 1",
        "【無料試し読み増量版】架空の漫画 1",
        "無料試し読み版「架空の雑誌」",
        "架空の漫画 1【無料お試し版】",
        "架空の漫画 1（サンプル）",
        "架空の漫画 1 立ち読み版",
        "架空の漫画 1【無料】",
        "架空の漫画 1【期間限定無料版 2027年1月31日まで】",
        "架空の漫画 1【無料お試し読み増量版】",
        "架空の漫画 1【期間限定　無料お試し版】",
    ] {
        assert!(kobo("a", title).build().unwrap().is_sample(), "{title}");
    }
}

#[test]
fn bought_books_that_only_mention_such_words_are_not_samples() {
    for title in [
        "無料より高いものはない",
        "サンプル数の統計学",
        "試し読みの歴史",
        "架空の漫画 1【無料特典付き】",
        "架空の漫画 1【試し読み小冊子付】",
        "架空の漫画 1【無料小冊子つき】",
        "無料版ツールではじめる架空の動画編集",
        "架空言語入門（サンプルコード対応）",
        "架空の表計算［サンプルファイルダウンロード可］",
        "架空のブログ術（無料で始める編）",
        "お試し版の作り方",
        "架空の全集（立ち読み厳禁）",
        "架空の漫画 1【期間限定版】",
        "架空の漫画 1",
    ] {
        assert!(!kobo("a", title).build().unwrap().is_sample(), "{title}");
    }
}

#[test]
fn a_sample_never_appears_when_the_same_book_was_bought() {
    let bought = kobo("a", "架空の漫画 1")
        .authors(&["山田"])
        .build()
        .unwrap();
    let samples = [
        kobo("b", "架空の漫画 1").sample(),
        kobo("b", "架空の漫画【期間限定無料】 1"),
        kobo("b", "架空の漫画（１）【無料お試し版】"),
        kobo("b", "架空の漫画 1 立ち読み版"),
        kobo("b", "無料試し読み版「架空の漫画 1」"),
    ];
    for sample in samples {
        let sample = sample.authors(&["山田"]).build().unwrap();
        let library =
            library_of(Store::Kobo, vec![sample.clone(), bought.clone()]);
        let shelf = library.view(&ViewQuery {
            show_samples: true,
            ..ViewQuery::default()
        });
        assert_eq!(shelf.len(), 1, "{}", sample.title().as_str());
        assert!(shelf[0].holdings().iter().all(|held| !held.is_sample()));
    }
}

#[test]
fn a_book_bought_in_one_store_hides_the_sample_of_another() {
    let sample = kindle("A", "架空の漫画 1").sample().authors(&["山田"]);
    let bought = kobo("b", "架空の漫画 1").authors(&["山田"]);
    let library = hondana_testkit::shelf([sample, bought]).unwrap();
    let shelf = library.view(&ViewQuery {
        show_samples: true,
        ..ViewQuery::default()
    });
    assert_eq!(shelf.len(), 1);
    assert_eq!(shelf[0].stores(), [Store::Kobo]);
}

#[test]
fn a_sample_of_another_volume_or_author_is_still_shown() {
    let library = library_of(
        Store::Kobo,
        vec![
            kobo("a", "架空の漫画 1")
                .authors(&["山田"])
                .build()
                .unwrap(),
            kobo("b", "架空の漫画 2")
                .sample()
                .authors(&["山田"])
                .build()
                .unwrap(),
            kobo("c", "架空の漫画 1")
                .sample()
                .authors(&["別人"])
                .build()
                .unwrap(),
        ],
    );
    assert_eq!(titles(&library, true).len(), 3);
}

#[test]
fn counts_and_news_are_about_books_you_own() {
    let mut library = library_of(
        Store::Kobo,
        vec![
            kobo("a", "本").build().unwrap(),
            kobo("s", "見本").sample().build().unwrap(),
        ],
    );
    assert_eq!(library.count(Store::Kobo), 1);
    assert_eq!(library.sample_count(), 1);
    let fresh = [
        kobo("a", "本").build().unwrap(),
        kobo("t", "別の見本").sample().build().unwrap(),
    ];
    assert_eq!(
        library.change_for(Store::Kobo, &fresh),
        StoreChange::default()
    );
    library.refresh_known(Store::Kobo, &fresh);
    assert_eq!(library.sample_count(), 1);
}

#[test]
fn buying_a_book_you_had_as_a_sample_is_news_and_is_not_applied_quietly() {
    let mut library = library_of(
        Store::Kobo,
        vec![kobo("s", "見本").sample().build().unwrap()],
    );
    let bought = [kobo("s", "見本").build().unwrap()];
    assert_eq!(
        library.change_for(Store::Kobo, &bought),
        StoreChange { added: 1, gone: 0 }
    );
    library.refresh_known(Store::Kobo, &bought);
    assert_eq!(library.count(Store::Kobo), 0);
}

#[test]
fn a_saved_book_that_turns_out_to_be_a_sample_is_quietly_marked() {
    let mut library =
        library_of(Store::Kindle, vec![kindle("A", "見本").build().unwrap()]);
    library.refresh_known(
        Store::Kindle,
        &[kindle("A", "見本").sample().build().unwrap()],
    );
    assert_eq!(
        (library.count(Store::Kindle), library.sample_count()),
        (0, 1)
    );
}

#[test]
fn a_sample_without_an_author_is_still_recognised_as_the_bought_book() {
    let library = library_of(
        Store::Kobo,
        vec![
            kobo("a", "架空の漫画 1")
                .authors(&["山田"])
                .build()
                .unwrap(),
            kobo("b", "架空の漫画 1").sample().build().unwrap(),
        ],
    );
    assert_eq!(titles(&library, true).len(), 1);
}

#[test]
fn a_sample_does_not_fill_a_gap_in_a_series() {
    use hondana_domain::{Grouping, ShelfGroup, group_entries};
    let volume = |n: u32| kobo(&format!("v{n}"), &format!("架空の冒険 {n}"));
    let mut books: Vec<Holding> =
        [1, 2, 3, 5].map(|n| volume(n).build().unwrap()).to_vec();
    books.push(volume(4).sample().build().unwrap());
    let shown = library_of(Store::Kobo, books).view(&ViewQuery {
        show_samples: true,
        ..ViewQuery::default()
    });
    let groups = group_entries(shown, Grouping::Series);
    let Some(ShelfGroup::Series(series)) = groups.first() else {
        panic!("シリーズにまとまる");
    };
    assert_eq!(series.missing_volumes(), [4]);
    assert_eq!(
        (
            series.count(Store::Kobo),
            series.owned_count(),
            series.sample_count()
        ),
        (4, 4, 1)
    );
}

#[test]
fn when_a_store_lists_a_book_and_its_sample_under_one_number_the_book_wins() {
    let mut library =
        library_of(Store::Kobo, vec![kobo("a", "本").build().unwrap()]);
    library.refresh_known(
        Store::Kobo,
        &[
            kobo("a", "本").build().unwrap(),
            kobo("a", "本").sample().build().unwrap(),
        ],
    );
    assert_eq!(library.count(Store::Kobo), 1);
}

#[test]
fn only_the_mark_the_store_gave_is_kept_as_a_mark() {
    assert!(
        !kobo("a", "架空の漫画【期間限定無料】 1")
            .build()
            .unwrap()
            .marked_by_store()
    );
    assert!(
        kobo("a", "見本")
            .sample()
            .build()
            .unwrap()
            .marked_by_store()
    );
}

#[test]
fn a_book_that_turns_out_to_be_a_sample_is_not_reported_as_gone() {
    let library = library_of(
        Store::Kobo,
        vec![
            kobo("a", "本").build().unwrap(),
            kobo("s", "見本").build().unwrap(),
        ],
    );
    let fresh = [
        kobo("a", "本").build().unwrap(),
        kobo("s", "見本").sample().build().unwrap(),
        kobo("n", "新刊").build().unwrap(),
    ];
    let change = library.change_for(Store::Kobo, &fresh);
    assert_eq!((change.added, change.gone), (1, 0));
}

#[test]
fn samples_of_bought_books_are_not_counted_as_showable() {
    let library = library_of(
        Store::Kobo,
        vec![
            kobo("a", "架空の漫画 1").build().unwrap(),
            kobo("s", "架空の漫画 1").sample().build().unwrap(),
        ],
    );
    assert_eq!(library.sample_count(), 0);
}

#[test]
fn choosing_a_store_puts_the_copy_of_that_store_first() {
    let mut library = library_of(
        Store::Kindle,
        vec![hondana_testkit::kindle("K", "両方の本").build().unwrap()],
    );
    library.replace_store(
        Store::Kobo,
        vec![kobo("a", "両方の本").build().unwrap()],
    );
    for store in [Store::Kindle, Store::Kobo] {
        let query = ViewQuery {
            store: Some(store),
            ..ViewQuery::default()
        };
        assert_eq!(library.view(&query)[0].holdings()[0].store(), store);
    }
}
