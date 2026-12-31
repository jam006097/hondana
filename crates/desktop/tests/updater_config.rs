#![allow(clippy::unwrap_used)]

use hondana_adapters::desktop::UPDATE_ENDPOINT;
use serde_json::Value;

fn config() -> Value {
    serde_json::from_str(include_str!("../tauri.conf.json")).unwrap()
}

#[test]
fn the_app_asks_only_its_own_site_for_updates() {
    let endpoints = &config()["plugins"]["updater"]["endpoints"];
    assert_eq!(endpoints, &serde_json::json!([UPDATE_ENDPOINT]));
}

#[test]
fn an_update_must_be_signed_for_the_version_it_claims() {
    assert_eq!(
        config()["plugins"]["updater"]["requireSignedVersion"],
        Value::Bool(true)
    );
}

#[test]
fn no_dangerous_updater_switch_is_turned_on() {
    let updater = config()["plugins"]["updater"].as_object().unwrap().clone();
    assert!(
        updater.keys().all(
            |key| !key.starts_with("dangerous") && key != "allowDowngrades"
        )
    );
}

#[test]
fn builds_produce_signed_update_files() {
    assert_eq!(
        config()["bundle"]["createUpdaterArtifacts"],
        Value::Bool(true)
    );
}

const PUBLIC_KEY_HEADER: &str =
    "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBr";

#[test]
fn the_committed_key_file_is_empty_or_a_public_key() {
    let key = include_str!("../updater.pub").trim();
    assert!(key.is_empty() || key.starts_with(PUBLIC_KEY_HEADER));
}

#[test]
fn mac_builds_have_a_mac_icon() {
    const MAC_ICON: &str = "icons/icon.icns";
    let icons = config()["bundle"]["icon"].as_array().unwrap().clone();
    assert!(icons.contains(&Value::from(MAC_ICON)));
    let bytes = std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(MAC_ICON),
    )
    .unwrap();
    assert!(bytes.starts_with(b"icns"));
}
