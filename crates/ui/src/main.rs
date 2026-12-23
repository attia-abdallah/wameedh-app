//! Entry point of the Wameedh interface (web, and inside Tauri).

mod addresses;
mod app;
#[allow(
    dead_code,
    unused_imports,
    reason = "controls are used as screens are built"
)]
mod controls;
#[cfg(debug_assertions)]
mod debug;
mod fonts;
#[cfg(debug_assertions)]
mod gallery;
mod i18n;
#[allow(dead_code, reason = "icons are used as screens are built")]
mod icons;
mod pdf;
mod prefs;
mod screens;
mod session;
mod shared;
mod zip;

fn main() {
    console_error_panic_hook::set_once();
    // The static launch frame from index.html, shown while this code downloaded.
    if let Some(boot) = leptos::prelude::document().get_element_by_id("boot") {
        boot.remove();
    }
    leptos::mount::mount_to_body(app::App);
}
