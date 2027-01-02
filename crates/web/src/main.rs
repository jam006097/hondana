#![deny(clippy::non_ascii_literal, non_ascii_idents)]
mod app;
mod desktop_bridge;

fn main() {
    leptos::mount::mount_to_body(app::App);
}
