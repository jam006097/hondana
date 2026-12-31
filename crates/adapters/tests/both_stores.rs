#![allow(clippy::unwrap_used)]

use hondana_adapters::{library_from_json, library_to_json, parse_import};
use hondana_domain::{
    Grouping, HttpsUrl, Library, ShelfGroup, Store, ViewQuery, group_entries,
};
use serde_json::{Value, json};

fn imported(store: &str, items: &[Value]) -> Library {
    let mut library = Library::default();
    add(&mut library, store, items);
    library
}

fn add(library: &mut Library, store: &str, items: &[Value]) {
    let list = json!({"format": "hondana-import", "version": 1,
        "store": store, "items": items});
    let result = parse_import(&list.to_string()).unwrap();
    assert_eq!(result.skipped, 0);
    library.replace_store(result.store, result.holdings);
}

fn numbered(
    books: &[(&str, &str)],
    item: impl Fn(u32, &str, &str) -> Value,
) -> Vec<Value> {
    (1..)
        .zip(books)
        .map(|(n, (title, authors))| item(n, title, authors))
        .collect()
}

fn shelf(kindle: &[(&str, &str)], kobo: &[(&str, &str)]) -> Library {
    let kindle_items = numbered(kindle, |n, title, authors| {
        json!({"asin": format!("B{n:09}"), "title": title,
            "authors": [authors]})
    });
    let kobo_items = numbered(kobo, |n, title, authors| {
        let id = format!("k{n}");
        json!({"id": id, "title": title, "authors": authors})
    });
    let mut library = imported("kindle", &kindle_items);
    add(&mut library, "kobo", &kobo_items);
    library
}

fn row(group: &ShelfGroup) -> (String, usize, usize, usize) {
    let (name, entries) = match group {
        ShelfGroup::Single(entry) => {
            (entry.title().as_str().to_owned(), vec![entry.clone()])
        }
        ShelfGroup::Series(bundle) | ShelfGroup::Author(bundle) => {
            (bundle.name().to_owned(), bundle.entries().to_vec())
        }
    };
    let held = |store| {
        entries
            .iter()
            .filter(|e| e.stores().contains(&store))
            .count()
    };
    (name, entries.len(), held(Store::Kindle), held(Store::Kobo))
}

fn rows(
    library: &Library,
    grouping: Grouping,
) -> Vec<(String, usize, usize, usize)> {
    let query = ViewQuery {
        show_samples: true,
        ..ViewQuery::default()
    };
    group_entries(library.view(&query), grouping)
        .iter()
        .map(row)
        .collect()
}

fn one(
    name: &str,
    books: usize,
    kindle: usize,
    kobo: usize,
) -> Vec<(String, usize, usize, usize)> {
    vec![(name.to_owned(), books, kindle, kobo)]
}

#[test]
fn volumes_split_between_the_stores_are_one_series() {
    let library = shelf(
        &[
            (
                "架空不動産（１８） (架空コミックス) (Japanese Edition)",
                "山田アキラ:佐藤武:鈴木光博:",
            ),
            (
                "架空不動産（１９） (架空コミックス)",
                "山田アキラ:佐藤武:鈴木光博:",
            ),
        ],
        &[
            ("架空不動産（１）", "山田アキラ/佐藤武/鈴木光博"),
            ("架空不動産（２）", "山田アキラ/佐藤武/鈴木光博"),
        ],
    );
    assert_eq!(rows(&library, Grouping::Series), one("架空不動産", 4, 2, 2));
    assert_eq!(rows(&library, Grouping::Author), one("山田アキラ", 4, 2, 2));
}

const ONE_BOOK_IN_TWO_STORES: [(&str, &str); 11] = [
    (
        "架空のふたり　26巻 (架空コミックス) (Japanese Edition)",
        "架空のふたり　26巻",
    ),
    (
        "架空のふたり　15巻: 架空コミックス (Japanese Edition)",
        "架空のふたり　15巻",
    ),
    (
        "架空廻戦 11 (架空コミックスDIGITAL) (Japanese Edition)",
        "架空廻戦 11",
    ),
    (
        "架空～医師ヨワイ～ 7 (架空コミックスDIGITAL)",
        "架空〜医師ヨワイ〜 7",
    ),
    ("架空の冒険 第3巻", "架空の冒険（３）"),
    ("架空の城 第十二巻 (架空文庫)", "架空の城（１２）"),
    ("架空の城Ⅱ", "架空の城 二"),
    ("架空の孤城 (Japanese Edition)", "架空の孤城"),
    ("架空の猫 （架空文庫） (Japanese Edition)", "架空の猫"),
    (
        "架空の投資――不滅の真理 (Japanese Edition)",
        "架空の投資ーー不滅の真理",
    ),
    ("架空の旅 (架空情報版(国内)) (Japanese Edition)", "架空の旅"),
];

#[test]
fn the_same_volume_bought_in_both_stores_is_one_book() {
    for (kindle, kobo) in ONE_BOOK_IN_TWO_STORES {
        let library = shelf(&[(kindle, "山田 太郎:")], &[(kobo, "山田太郎")]);
        let entries = library.view(&ViewQuery::default());
        assert_eq!(entries.len(), 1, "{kindle} / {kobo}");
    }
}

#[test]
fn the_same_book_is_found_when_the_stores_list_authors_in_another_order() {
    let library = shelf(
        &[("架空物語（１）", "大山:西田:")],
        &[("架空物語（１）", "西田/大山")],
    );
    assert_eq!(library.view(&ViewQuery::default()).len(), 1);
}

const DIFFERENT_BOOKS: [(&str, &str); 14] = [
    ("架空の冒険（１）", "架空の冒険（２）"),
    (
        "架空の冒険 カラー版 1 (架空コミックス)",
        "架空の冒険 モノクロ版 1",
    ),
    ("架空の冒険 1", "架空の冒険【分冊版】　1"),
    ("架空のゲーム〈原著第8版〉", "架空のゲーム〈原著第6版〉"),
    ("架空ガイド（2020年版）", "架空ガイド（2021年版）"),
    ("架空OS 11 入門", "架空OS 11 上級"),
    ("架空の冒険", "架空の冒険 1"),
    ("架空の冒険 外伝", "架空の冒険"),
    ("架空の冒険 第1話", "架空の冒険 1"),
    ("架空の冒険 第一話", "架空の冒険 一"),
    ("架空の城 全三巻", "架空の城 三"),
    ("架空の城 第一巻 朝の章", "架空の城 第一巻 夜の章"),
    ("第一集: 「朝の話」 架空の生活", "架空の生活 一"),
    ("架空の冒険 第1話", "架空の冒険 第1話～第5話まとめ"),
];

#[test]
fn different_books_never_become_one() {
    for (kindle, kobo) in DIFFERENT_BOOKS {
        let library = shelf(&[(kindle, "山田 太郎:")], &[(kobo, "山田太郎")]);
        let entries = library.view(&ViewQuery::default());
        assert_eq!(entries.len(), 2, "{kindle} / {kobo}");
    }
    let strangers = shelf(&[("架空入門", "山田:")], &[("架空入門", "佐藤")]);
    assert_eq!(strangers.view(&ViewQuery::default()).len(), 2);
}

#[test]
fn two_editions_in_one_store_stay_two_books() {
    let library = shelf(
        &[
            ("架空の猫 (赤文庫)", "山田:"),
            ("架空の猫 (青文庫)", "山田:"),
        ],
        &[],
    );
    assert_eq!(library.view(&ViewQuery::default()).len(), 2);
}

#[test]
fn trial_copies_join_the_series_they_belong_to() {
    let library = shelf(
        &[
            (
                "架空の葬送（１）【期間限定　無料お試し版】 (架空コミックス) (Japanese Edition)",
                "山田:",
            ),
            (
                "架空の葬送（１０） (架空コミックス) (Japanese Edition)",
                "山田:",
            ),
        ],
        &[
            ("架空の葬送【期間限定無料】 2", "山田"),
            ("【無料試し読み増量版】 架空の葬送　3", "山田"),
        ],
    );
    assert_eq!(rows(&library, Grouping::Series), one("架空の葬送", 4, 2, 2));
}

#[test]
fn split_editions_are_a_series_of_their_own() {
    let library = shelf(
        &[("架空の農家 1", "山田:"), ("架空の農家 2", "山田:")],
        &[
            ("架空の農家【分冊版】　1", "山田"),
            ("架空の農家【分冊版】　2", "山田"),
        ],
    );
    let names: Vec<String> = rows(&library, Grouping::Series)
        .into_iter()
        .map(|r| r.0)
        .collect();
    assert_eq!(names, ["架空の農家", "架空の農家【分冊版】"]);
}

#[test]
fn a_shelf_saved_with_joined_author_names_is_still_grouped() {
    let saved = json!({"version": 1, "holdings": [{
        "store": "kindle",
        "item_id": "B000000001",
        "title": "架空不動産（２） (架空コミックス)",
        "authors": ["山田:佐藤:"],
        "open_url": "https://read.amazon.co.jp/?asin=B000000001",
    }, {
        "store": "kobo",
        "item_id": "k1",
        "title": "架空不動産（１）",
        "authors": ["山田", "佐藤"],
        "open_url": "https://books.rakuten.co.jp/e-book/kobo/library/",
    }]});
    let library = library_from_json(&saved.to_string()).unwrap();
    assert_eq!(rows(&library, Grouping::Series), one("架空不動産", 2, 1, 1));
    let again = library_from_json(&library_to_json(&library)).unwrap();
    assert_eq!(again, library);
}

#[test]
fn kobo_covers_come_from_the_rakuten_image_server() {
    let cover = "https://tshop.r10s.jp/rakutenkobo-ebooks/cabinet/1/2.jpg";
    let book = json!({"id": "k1", "title": "架空の本", "coverUrl": cover});
    let library = imported("kobo", &[book]);
    let shown = library.view(&ViewQuery::default());
    assert_eq!(shown[0].cover_url().map(HttpsUrl::as_str), Some(cover));
}
