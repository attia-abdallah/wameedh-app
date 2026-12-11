//! Entry point of the Wameedh interface (web, and inside Tauri).

mod app;
mod i18n;
mod prefs;

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(app::App);
}
