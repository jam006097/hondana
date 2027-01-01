use std::io::Write;

const APP_COMMANDS: &[&str] = &[
    "open_store_page",
    "open_store_window",
    "collect_from_store",
    "open_kindle_book",
    "prepare_reader",
    "check_login",
    "open_in_reader",
    "check_for_update",
    "install_update",
];

fn main() {
    let manifest = tauri_build::AppManifest::new().commands(APP_COMMANDS);
    if let Err(error) = tauri_build::try_build(
        tauri_build::Attributes::new().app_manifest(manifest),
    ) {
        let _reported = writeln!(std::io::stderr(), "{error}");
        std::process::exit(1);
    }
}
