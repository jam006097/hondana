#![deny(clippy::non_ascii_literal, non_ascii_idents)]
mod app;
mod desktop_bridge;
mod device_storage;

fn main() {
    leptos::mount::mount_to_body(app::App);
}
