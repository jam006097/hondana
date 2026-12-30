mod app;
mod bookmarklet;
mod device_storage;

fn main() {
    leptos::mount::mount_to_body(app::App);
}
