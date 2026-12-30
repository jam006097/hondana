mod app;
mod bookmarklet;
mod desktop_bridge;
mod device_storage;

fn main() {
    leptos::mount::mount_to_body(app::App);
}
