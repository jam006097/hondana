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

const KANJI_DIGITS: [&str; 10] =
    ["", "一", "二", "三", "四", "五", "六", "七", "八", "九"];

fn kanji_digit(value: u32) -> &'static str {
    KANJI_DIGITS.get(usize::try_from(value).unwrap()).unwrap()
}

fn kanji_place(value: u32, unit: &str) -> String {
    match value {
        0 => String::new(),
        1 => unit.to_owned(),
        _ => format!("{}{unit}", kanji_digit(value)),
    }
}

fn kanji(number: u32) -> String {
    let hundreds = kanji_place(number.div_euclid(100), "百");
    let tens = kanji_place(number.div_euclid(10) % 10, "十");
    format!("{hundreds}{tens}{}", kanji_digit(number % 10))
}

#[test]
fn every_kanji_number_is_read_as_a_volume() {
    for number in 1..=999 {
        let written = kanji(number);
        for title in [
            format!("架空の城 第{written}巻"),
            format!("架空の城 {written}"),
            format!("架空の城（{written}）"),
            format!("架空の城{written}巻"),
        ] {
            assert_eq!(split(&title), numbered("架空の城", number), "{title}");
        }
    }
    assert_eq!(split("架空の城 零"), numbered("架空の城", 0));
    assert_eq!(split("架空の城 第〇巻"), numbered("架空の城", 0));
}

#[test]
fn digits_side_by_side_need_a_volume_word() {
    assert_eq!(split("架空の城 第二三巻"), numbered("架空の城", 23));
    assert_eq!(split("架空の城 一〇巻"), numbered("架空の城", 10));
    assert_eq!(split("架空の城 第一〇五巻"), numbered("架空の城", 105));
    assert_eq!(
        split("架空の城 山田 一二三"),
        unnumbered("架空の城 山田 一二三")
    );
    assert_eq!(
        split("架空の城 第一二三四巻"),
        unnumbered("架空の城 第一二三四巻")
    );
}

#[test]
fn malformed_kanji_numbers_are_not_volumes() {
    for title in [
        "架空の城 十十",
        "架空の城 二三十",
        "架空の城 十百",
        "架空の城 十二三",
    ] {
        assert_eq!(split(title), unnumbered(title));
    }
}

#[test]
fn old_kanji_and_number_signs_are_read() {
    assert_eq!(split("架空の城 壱"), numbered("架空の城", 1));
    assert_eq!(split("架空の城 弐巻"), numbered("架空の城", 2));
    assert_eq!(split("架空の城 第参巻"), numbered("架空の城", 3));
    assert_eq!(split("架空の城Ⅱ"), numbered("架空の城", 2));
    assert_eq!(split("架空の城 Ⅻ"), numbered("架空の城", 12));
    assert_eq!(split("架空の城②"), numbered("架空の城", 2));
    assert_eq!(split("架空の城 ⑳"), numbered("架空の城", 20));
    assert_eq!(split("架空の城Ⅱ（３）"), numbered("架空の城Ⅱ", 3));
    assert_eq!(split("Ⅱ"), unnumbered("Ⅱ"));
}

#[test]
fn kanji_volumes_are_written_in_many_ways() {
    for title in [
        "架空の城 第三巻",
        "架空の城第三巻",
        "架空の城 三巻",
        "架空の城【三】",
        "架空の城 第三集",
        "架空の城 第三冊",
        "架空の城 巻三",
        "架空の城 巻の三",
        "架空の城 巻ノ三",
        "架空の城 巻之三",
        "架空の城 其の三",
        "架空の城 其ノ三",
        "架空の城 その三",
        "架空の城 第3集",
        "架空の城 第三巻 (架空文庫) (Japanese Edition)",
    ] {
        assert_eq!(split(title), numbered("架空の城", 3), "{title}");
    }
    assert_eq!(split("架空の城 第十話"), numbered("架空の城", 10));
}

#[test]
fn a_subtitle_may_follow_a_kanji_volume() {
    assert_eq!(split("架空の城（三） 旅立ちの章"), numbered("架空の城", 3));
    assert_eq!(split("架空の城 第三巻 旅立ちの章"), numbered("架空の城", 3));
    assert_eq!(split("架空の城 第三集 旅立ちの章"), numbered("架空の城", 3));
    assert_eq!(split("架空の城 第三話「カエル」"), numbered("架空の城", 3));
}

#[test]
fn a_volume_at_the_start_is_followed_by_the_series() {
    assert_eq!(
        split("第一集: 「朝の話 他」 架空の生活 (Japanese Edition)"),
        numbered("架空の生活", 1)
    );
    assert_eq!(
        split("第2集: 『昼の話 他』 架空の生活"),
        numbered("架空の生活", 2)
    );
    assert_eq!(split("第三巻　架空の生活"), numbered("架空の生活", 3));
    assert_eq!(split("第四話：架空の生活"), numbered("架空の生活", 4));
    assert_eq!(split("第五集 「朝の話」"), unnumbered("第五集 「朝の話」"));
    assert_eq!(split("第六集"), unnumbered("第六集"));
    assert_eq!(split("第一話題の本"), unnumbered("第一話題の本"));
    assert_eq!(split("第七集 「閉じない話"), numbered("「閉じない話", 7));
}

#[test]
fn kanji_numbers_inside_a_name_stay_in_the_name() {
    for title in [
        "七つの架空",
        "三十の架空",
        "三千円の架空",
        "架空の四騎士",
        "架空の一人旅",
        "架空士 第一次試験 要点整理",
        "架空の 一 生",
        "架空の絵巻",
        "架空の全集",
        "架空三",
    ] {
        assert_eq!(split(title), unnumbered(title));
    }
    assert_eq!(split("七つの架空（１）"), numbered("七つの架空", 1));
    assert_eq!(split("十二の架空 三"), numbered("十二の架空", 3));
}

#[test]
fn sets_of_volumes_are_not_one_volume() {
    for title in [
        "架空の城 全三巻",
        "架空の城 全3巻",
        "架空の城 一～三巻",
        "架空の城 全3巻 合本",
        "架空選集1～3まとめ",
    ] {
        assert_eq!(split(title), unnumbered(title));
    }
}
