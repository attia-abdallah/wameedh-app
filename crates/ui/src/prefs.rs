//! What the person chose on this device: language and theme. Kept in local storage so
//! the first paint is already in the right language and colours.

use wameedh_core::Lang;

const LANG_KEY: &str = "wameedh.lang";
const THEME_KEY: &str = "wameedh.theme";
const AGREED_KEY: &str = "wameedh.agreed";

/// Night is the default; Frostlight is the day theme (`data-theme="day"` in the tokens).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Theme {
    #[default]
    Night,
    Frostlight,
}

impl Theme {
    pub fn attr(self) -> &'static str {
        match self {
            Theme::Night => "night",
            Theme::Frostlight => "day",
        }
    }
}

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

/// The stored language, or `None` on first opening (P0.02 then asks).
pub fn stored_lang() -> Option<Lang> {
    storage()?
        .get_item(LANG_KEY)
        .ok()?
        .as_deref()
        .and_then(Lang::from_tag)
}

pub fn store_lang(lang: Lang) {
    if let Some(s) = storage() {
        let _ = s.set_item(LANG_KEY, lang.tag());
    }
}

pub fn stored_theme() -> Theme {
    match storage()
        .and_then(|s| s.get_item(THEME_KEY).ok().flatten())
        .as_deref()
    {
        Some("day") => Theme::Frostlight,
        _ => Theme::Night,
    }
}

pub fn store_theme(theme: Theme) {
    if let Some(s) = storage() {
        let _ = s.set_item(THEME_KEY, theme.attr());
    }
}

/// The browser's or phone's language, used before the person picks one.
pub fn device_lang() -> Lang {
    web_sys::window()
        .and_then(|w| w.navigator().language())
        .as_deref()
        .and_then(Lang::from_tag)
        .unwrap_or_default()
}

/// Whether the terms were agreed on this device (P0.02, the only prompt in the app).
pub fn agreed() -> bool {
    storage()
        .and_then(|s| s.get_item(AGREED_KEY).ok().flatten())
        .is_some()
}

pub fn store_agreed() {
    if let Some(s) = storage() {
        let _ = s.set_item(AGREED_KEY, "1");
    }
}

const SIDEBAR_KEY: &str = "wameedh.sidebar";

/// Whether the PC sidebar is open on this device; open unless folded before.
pub fn sidebar_open() -> bool {
    storage()
        .and_then(|s| s.get_item(SIDEBAR_KEY).ok().flatten())
        .as_deref()
        != Some("folded")
}

pub fn store_sidebar_open(open: bool) {
    if let Some(s) = storage() {
        let _ = s.set_item(SIDEBAR_KEY, if open { "open" } else { "folded" });
    }
}

const INVENTORY_KEY: &str = "wameedh.inventory";

/// Whether this device shows the inventory (P9.01) as a grid; the list until then (R121).
pub fn inventory_grid() -> bool {
    storage()
        .and_then(|s| s.get_item(INVENTORY_KEY).ok().flatten())
        .as_deref()
        == Some("grid")
}

const COMPONENTS_KEY: &str = "wameedh.components";

/// Whether this device shows the public components (P9.11) as a grid; so until the list is
/// chosen, since members look for a part by its look (R120).
pub fn components_grid() -> bool {
    storage()
        .and_then(|s| s.get_item(COMPONENTS_KEY).ok().flatten())
        .as_deref()
        != Some("list")
}

pub fn store_components_grid(grid: bool) {
    if let Some(s) = storage() {
        let _ = s.set_item(COMPONENTS_KEY, if grid { "grid" } else { "list" });
    }
}

pub fn store_inventory_grid(grid: bool) {
    if let Some(s) = storage() {
        let _ = s.set_item(INVENTORY_KEY, if grid { "grid" } else { "list" });
    }
}

/// P0.20 notification choices, kept on this device until push arrives (phase 2), when
/// they move to the account. All on by default, as in Figma.
pub fn notify(kind: &str) -> bool {
    storage()
        .and_then(|s| s.get_item(&format!("wameedh.notify.{kind}")).ok().flatten())
        .is_none_or(|v| v != "off")
}

pub fn store_notify(kind: &str, on: bool) {
    if let Some(s) = storage() {
        let _ = s.set_item(
            &format!("wameedh.notify.{kind}"),
            if on { "on" } else { "off" },
        );
    }
}
