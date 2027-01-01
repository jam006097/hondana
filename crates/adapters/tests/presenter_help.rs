#![allow(clippy::unwrap_used)]

#[test]
fn every_question_mark_has_a_short_title_and_answer() {
    use hondana_adapters::presenter::HelpTopic;
    for topic in HelpTopic::ALL {
        let help = topic.help();
        assert!(!help.title.is_empty(), "{topic:?}");
        assert!(help.body.chars().count() >= 20, "{topic:?}");
        assert!(
            help.body.chars().count() <= 160,
            "{topic:?} は短く: {}",
            help.body
        );
        assert!(topic.button_label().starts_with('「'), "{topic:?}");
        assert!(topic.button_label().ends_with("」の説明"), "{topic:?}");
    }
}

#[test]
fn help_speaks_about_the_desktop_app() {
    use hondana_adapters::presenter::HelpTopic;
    assert!(HelpTopic::IMPORT.help().body.contains("読み込む"));
    assert!(HelpTopic::SAVING.help().body.contains("パソコン"));
    assert!(HelpTopic::PRIVACY.help().body.contains("ログイン情報"));
}

#[test]
fn help_topics_have_distinct_keys() {
    use hondana_adapters::presenter::HelpTopic;
    let keys: std::collections::BTreeSet<&str> =
        HelpTopic::ALL.iter().map(|t| t.key()).collect();
    assert_eq!(keys.len(), HelpTopic::ALL.len());
}

#[test]
fn a_question_mark_is_named_after_what_it_explains() {
    use hondana_adapters::presenter::HelpTopic;
    assert_eq!(HelpTopic::GROUPING.button_label(), "「まとめ方」の説明");
    assert_eq!(HelpTopic::SAVING.help().title, "保存");
}

#[test]
fn only_question_marks_set_apart_carry_a_visible_label() {
    use hondana_adapters::presenter::HelpTopic;
    let labeled: Vec<_> = HelpTopic::ALL
        .iter()
        .filter_map(|t| t.chip_label())
        .collect();
    assert_eq!(labeled, vec!["ログインについて", "安心して使えるしくみ"]);
}

#[test]
fn the_reading_help_points_to_the_refresh_button() {
    use hondana_adapters::presenter::HelpTopic;
    assert!(HelpTopic::IMPORT.help().body.contains("一覧を更新"));
}

#[test]
fn the_open_book_help_tells_the_keys() {
    use hondana_adapters::presenter::HelpTopic;
    let body = HelpTopic::OPEN_BOOK.help().body;
    for key in ["矢印", "return", "⌘F"] {
        assert!(body.contains(key), "{key}: {body}");
    }
}
