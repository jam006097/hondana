#![allow(clippy::unwrap_used)]

use hondana_adapters::desktop::{
    UPDATE_BASE_URL, UPDATE_ENDPOINT, UpdateError, UpdateRelease,
    update_manifest, update_platform, updater_pubkey,
};
use hondana_adapters::presenter::UpdateNotice;

#[test]
fn without_a_public_key_the_app_does_not_check_for_updates() {
    assert_eq!(updater_pubkey(""), None);
    assert_eq!(updater_pubkey("  \n"), None);
    assert_eq!(updater_pubkey("dW50cnVzdGVk\n"), Some("dW50cnVzdGVk"));
}

#[test]
fn updates_come_from_the_app_own_site_over_https() {
    assert_eq!(UPDATE_BASE_URL, "https://hondana-efk.pages.dev/desktop");
    assert_eq!(
        UPDATE_ENDPOINT,
        "https://hondana-efk.pages.dev/desktop/latest.json"
    );
}

#[test]
fn only_the_two_mac_processors_have_an_update_platform() {
    assert_eq!(update_platform("aarch64"), Some("darwin-aarch64"));
    assert_eq!(update_platform("arm64"), Some("darwin-aarch64"));
    assert_eq!(update_platform("x86_64"), Some("darwin-x86_64"));
    assert_eq!(update_platform("riscv64"), None);
}

#[test]
fn a_release_names_its_file_and_address_from_version_and_processor() {
    let release = UpdateRelease::new("0.2.0", "aarch64").unwrap();
    assert_eq!(release.file_name(), "hondana-darwin-aarch64.app.tar.gz");
    assert_eq!(
        release.url(),
        "https://hondana-efk.pages.dev/desktop/0.2.0/hondana-darwin-aarch64.app.tar.gz"
    );
    assert!(UpdateRelease::new("0.2.0", "riscv64").is_none());
}

#[test]
fn a_release_version_must_be_plain_numbers() {
    assert!(UpdateRelease::new("1.10.3", "x86_64").is_some());
    for bad in ["", "1.2", "v1.2.3", "1.2.3-beta", "1.2.3/../x", "1..3"] {
        assert!(UpdateRelease::new(bad, "x86_64").is_none(), "{bad}");
    }
}

#[test]
fn the_update_list_follows_the_tauri_format() {
    let release = UpdateRelease::new("0.2.0", "x86_64").unwrap();
    let manifest: serde_json::Value = serde_json::from_str(&update_manifest(
        &release,
        "dW50cnVzdGVk",
        "2026-12-31T00:00:00Z",
    ))
    .unwrap();
    assert_eq!(
        manifest,
        serde_json::json!({
            "version": "0.2.0",
            "pub_date": "2026-12-31T00:00:00Z",
            "platforms": {
                "darwin-x86_64": {
                    "signature": "dW50cnVzdGVk",
                    "url": "https://hondana-efk.pages.dev/desktop/0.2.0/hondana-darwin-x86_64.app.tar.gz"
                }
            }
        })
    );
}

#[test]
fn update_errors_explain_what_happened() {
    assert_eq!(
        UpdateError::CheckFailed.to_string(),
        "新しい版を確かめられませんでした。ネットにつながっているか確かめて、もう一度押してください"
    );
    assert_eq!(UpdateError::NoUpdate.to_string(), "新しい版はありません");
    assert_eq!(
        UpdateError::InstallFailed.to_string(),
        "更新できませんでした。時間をおいてもう一度試してください"
    );
    assert_eq!(
        serde_json::to_string(&UpdateError::NoUpdate).unwrap(),
        serde_json::to_string("新しい版はありません").unwrap()
    );
}

#[test]
fn the_update_banner_names_the_version() {
    assert_eq!(
        UpdateNotice::available("0.2.0"),
        "新しい版（0.2.0）があります"
    );
    assert_eq!(UpdateNotice::BUTTON, "更新して再起動");
    assert_eq!(
        UpdateNotice::INSTALLING,
        "更新しています。終わるとアプリが再起動します…"
    );
}
