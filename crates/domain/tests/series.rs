#![allow(clippy::unwrap_used)]

use hondana_domain::{SeriesTitle, Title, Volume};

fn split(raw: &str) -> (String, Option<Volume>) {
    let series = SeriesTitle::of(&Title::parse(raw).unwrap());
    (series.name().to_owned(), series.volume())
}

fn numbered(name: &str, volume: u32) -> (String, Option<Volume>) {
    (name.to_owned(), Some(Volume::new(volume, 0)))
}

fn unnumbered(name: &str) -> (String, Option<Volume>) {
    (name.to_owned(), None)
}

#[test]
fn a_trailing_number_is_the_volume() {
    assert_eq!(split("架空の冒険 10"), numbered("架空の冒険", 10));
    assert_eq!(split("架空の冒険\u{3000}３"), numbered("架空の冒険", 3));
    assert_eq!(split("架空の冒険 0"), numbered("架空の冒険", 0));
    assert_eq!(split("架空の冒険 999"), numbered("架空の冒険", 999));
}

#[test]
fn volume_words_are_understood() {
    assert_eq!(split("架空の冒険 第5巻"), numbered("架空の冒険", 5));
    assert_eq!(split("架空の冒険第5巻"), numbered("架空の冒険", 5));
    assert_eq!(split("架空の冒険5巻"), numbered("架空の冒険", 5));
    assert_eq!(split("架空の冒険 Vol.7"), numbered("架空の冒険", 7));
    assert_eq!(split("架空の冒険 vol. 7"), numbered("架空の冒険", 7));
    assert_eq!(split("架空の冒険 #7"), numbered("架空の冒険", 7));
}

#[test]
fn a_number_in_brackets_is_the_volume() {
    assert_eq!(split("架空の冒険（１０）"), numbered("架空の冒険", 10));
    assert_eq!(split("架空の冒険(3)"), numbered("架空の冒険", 3));
    assert_eq!(split("架空の冒険【4】"), numbered("架空の冒険", 4));
}

#[test]
fn label_and_edition_names_are_not_part_of_the_series() {
    assert_eq!(
        split("架空の冒険（１０） (架空コミックス) (Japanese Edition)"),
        numbered("架空の冒険", 10)
    );
    assert_eq!(
        split("架空の冒険 2 (架空コミックスDIGITAL)"),
        numbered("架空の冒険", 2)
    );
    assert_eq!(
        split("架空の冒険 (Japanese Edition)"),
        unnumbered("架空の冒険")
    );
}

#[test]
fn a_subtitle_after_the_volume_is_ignored() {
    assert_eq!(
        split("架空の冒険（3） 旅立ちの章"),
        numbered("架空の冒険", 3)
    );
    assert_eq!(
        split("架空の冒険 第3巻 旅立ちの章"),
        numbered("架空の冒険", 3)
    );
}

#[test]
fn parts_are_ordered_first_middle_last() {
    assert_eq!(split("架空の城 上"), numbered("架空の城", 1));
    assert_eq!(split("架空の城（中）"), numbered("架空の城", 2));
    assert_eq!(split("架空の城 下巻"), numbered("架空の城", 3));
    assert_eq!(split("架空の城 前編"), numbered("架空の城", 1));
    assert_eq!(split("架空の城 中編"), numbered("架空の城", 2));
    assert_eq!(split("架空の城 後編"), numbered("架空の城", 3));
}

#[test]
fn half_volumes_sit_between_whole_ones() {
    let (name, volume) = split("架空の冒険 10.5");
    assert_eq!(name, "架空の冒険");
    assert_eq!(volume, Some(Volume::new(10, 5)));
    assert!(Volume::new(10, 0) < Volume::new(10, 5));
    assert!(Volume::new(10, 5) < Volume::new(11, 0));
}

#[test]
fn brackets_at_the_start_belong_to_the_name() {
    assert_eq!(split("【架空の子】"), unnumbered("【架空の子】"));
    assert_eq!(split("【架空の子】 1"), numbered("【架空の子】", 1));
}

#[test]
fn numbers_that_are_not_volumes_stay_in_the_name() {
    assert_eq!(split("架空の年 1984"), unnumbered("架空の年 1984"));
    assert_eq!(split("架空13"), unnumbered("架空13"));
    assert_eq!(split("架空13 2"), numbered("架空13", 2));
    assert_eq!(split("7"), unnumbered("7"));
    assert_eq!(split("(7)"), unnumbered("(7)"));
    assert_eq!(split("架空の冒険 1-3巻"), unnumbered("架空の冒険 1-3巻"));
    assert_eq!(split("架空の絵巻"), unnumbered("架空の絵巻"));
}

#[test]
fn a_comics_label_without_brackets_is_not_part_of_the_series() {
    assert_eq!(
        split("架空の恋愛事情10 架空コミックス (Japanese Edition)"),
        numbered("架空の恋愛事情", 10)
    );
    assert_eq!(
        split("架空の恋愛事情 架空コミックス"),
        unnumbered("架空の恋愛事情")
    );
    assert_eq!(
        split("架空のふたり　15巻: 架空コミックス (Japanese Edition)"),
        numbered("架空のふたり", 15)
    );
    assert_eq!(split("架空コミックス"), unnumbered("架空コミックス"));
}

#[test]
fn a_number_standing_alone_before_a_subtitle_is_the_volume() {
    assert_eq!(
        split("架空廻戦 0 架空高等専門学校 (架空コミックス)"),
        numbered("架空廻戦", 0)
    );
    assert_eq!(
        split("架空の冒険 第7部 カラー版 19 架空の冒険 第7部"),
        numbered("架空の冒険 第7部 カラー版", 19)
    );
}

#[test]
fn trial_marks_are_not_part_of_the_series() {
    assert_eq!(
        split("架空の冒険【期間限定無料】 57 (架空コミックス)"),
        numbered("架空の冒険", 57)
    );
    assert_eq!(
        split("架空の恋愛事情(310ページお試し読み) 架空コミックス"),
        unnumbered("架空の恋愛事情")
    );
    assert_eq!(split("【無料】"), unnumbered("【無料】"));
}

#[test]
fn nested_brackets_are_removed_as_one() {
    assert_eq!(
        split("架空の旅’21 (架空情報版(海外)) (Japanese Edition)"),
        unnumbered("架空の旅’21")
    );
    assert_eq!(split("架空の旅)"), unnumbered("架空の旅)"));
}

#[test]
fn a_colon_before_the_volume_is_not_part_of_the_series() {
    assert_eq!(
        split("架空しんちゃん ： 1 (架空コミックス)"),
        numbered("架空しんちゃん", 1)
    );
}

#[test]
fn episodes_sold_one_by_one_are_one_series() {
    assert_eq!(split("架空の迷宮 第10話"), numbered("架空の迷宮", 10));
    assert_eq!(
        split("架空の迷宮 第１１話「カエル」 (架空コミックス)"),
        numbered("架空の迷宮", 11)
    );
    assert_eq!(
        split("架空の迷宮 第100話＋第101話"),
        numbered("架空の迷宮", 100)
    );
    assert_eq!(
        split("架空の迷宮 第10話～第17話まとめ"),
        numbered("架空の迷宮", 10)
    );
    assert_eq!(split("架空の3話"), unnumbered("架空の3話"));
    assert_eq!(split("第2話"), unnumbered("第2話"));
}
