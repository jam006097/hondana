use hondana_adapters::presenter::{UpdateState, version_label};

const REASON: &str = "つながりませんでした";

fn available() -> UpdateState {
    UpdateState::Available(String::from("0.3.0"))
}

fn installing() -> UpdateState {
    UpdateState::Installing(String::from("0.3.0"))
}

fn failed() -> UpdateState {
    UpdateState::Checking.checked(Err(String::from(REASON)))
}

#[test]
fn before_anyone_asks_only_the_check_button_is_there() {
    let state = UpdateState::default();
    assert!(state.status().is_empty());
    assert_eq!(state.button_label(), "最新バージョンを確認");
    assert_eq!(state.offered(), None);
    assert!(!state.is_busy());
}

#[test]
fn while_checking_the_button_waits() {
    let state = UpdateState::Checking;
    assert_eq!(state.status().text(), "新しい版があるか確かめています…");
    assert!(state.is_busy());
}

#[test]
fn having_the_newest_version_is_said() {
    let state = UpdateState::Checking.checked(Ok(None));
    assert_eq!(state.status().text(), "お使いの版が最新です");
    assert!(!state.status().is_error());
    assert_eq!(state.offered(), None);
    assert!(!state.is_busy());
}

#[test]
fn a_newer_version_turns_the_button_into_an_update() {
    let state = UpdateState::Checking.checked(Ok(Some("0.3.0".to_owned())));
    assert_eq!(state, available());
    assert_eq!(state.status().text(), "新しい版（0.3.0）があります");
    assert_eq!(state.button_label(), "更新して再起動");
    assert_eq!(state.offered(), Some("0.3.0"));
    assert!(!state.is_busy());
}

#[test]
fn a_failed_check_gives_its_reason_and_can_be_tried_again() {
    let state = failed();
    assert_eq!(state.status().text(), REASON);
    assert!(state.status().is_error());
    assert_eq!(state.button_label(), "最新バージョンを確認");
    assert!(!state.is_busy());
}

#[test]
fn at_the_start_only_a_newer_version_changes_anything() {
    let quiet = UpdateState::default().found_at_start(None);
    assert_eq!(quiet, UpdateState::default());
    let found = UpdateState::default().found_at_start(Some("0.3.0".into()));
    assert_eq!(found, available());
    assert_eq!(failed().found_at_start(None), failed());
}

#[test]
fn a_late_answer_does_not_take_back_an_offer() {
    assert_eq!(available().checked(Ok(None)), available());
    assert_eq!(available().checked(Err(REASON.into())), available());
    let late = installing().found_at_start(Some("0.3.0".into()));
    assert_eq!(late, installing());
}

#[test]
fn installing_waits_and_a_failure_offers_the_update_again() {
    assert_eq!(available().installing(), installing());
    assert!(installing().is_busy());
    assert_eq!(
        installing().status().text(),
        "更新しています。終わるとアプリが再起動します…"
    );
    let state = installing().install_failed(REASON.to_owned());
    assert_eq!(state.status().text(), REASON);
    assert!(state.status().is_error());
    assert_eq!(state.offered(), Some("0.3.0"));
    assert_eq!(state.button_label(), "更新して再起動");
    assert!(!state.is_busy());
    assert_eq!(state.installing(), installing());
}

#[test]
fn nothing_is_installed_without_an_offer() {
    assert_eq!(UpdateState::Latest.installing(), UpdateState::Latest);
    let state = UpdateState::Latest.install_failed(REASON.to_owned());
    assert_eq!(state, UpdateState::Latest);
}

#[test]
fn the_running_version_is_shown_when_known() {
    assert_eq!(version_label(Some("0.2.1")), "バージョン 0.2.1");
    assert_eq!(version_label(None), "バージョン");
}
