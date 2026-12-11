//! Entry point of the Wameedh interface (web, and inside Tauri).

mod app;
#[allow(
    dead_code,
    unused_imports,
    reason = "controls are used as screens are built"
)]
mod controls;
#[cfg(debug_assertions)]
mod gallery;
mod i18n;
#[allow(dead_code, reason = "icons are used as screens are built")]
mod icons;
mod prefs;
mod screens;

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(app::App);
}
