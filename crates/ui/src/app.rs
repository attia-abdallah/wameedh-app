//! The app root: language, direction and theme on `<html>`, then the screens.
//! Screens are built one by one from the Figma frames (docs/build-ledger.md); until
//! P0.01 is built, the root shows the plain mark the launch flash ends on.

use leptos::prelude::*;
use wameedh_core::Lang;

use crate::i18n::t;
use crate::prefs::{self, Theme};
use crate::screens::launch::Launch;

/// What every screen can read: the language and the theme in use.
#[derive(Clone, Copy)]
pub struct Ui {
    pub lang: RwSignal<Lang>,
    pub theme: RwSignal<Theme>,
}

#[component]
pub fn App() -> impl IntoView {
    let ui = Ui {
        lang: RwSignal::new(prefs::stored_lang().unwrap_or_else(prefs::device_lang)),
        theme: RwSignal::new(prefs::stored_theme()),
    };
    provide_context(ui);

    // Keep <html lang dir data-theme> in step with the choices (design-rules 17:
    // dir and lang on the root, never a mirror transform).
    Effect::new(move |_| {
        let lang = ui.lang.get();
        let theme = ui.theme.get();
        if let Some(root) = document().document_element() {
            let _ = root.set_attribute("lang", lang.tag());
            let _ = root.set_attribute("dir", lang.dir().as_attr());
            let _ = root.set_attribute("data-theme", theme.attr());
        }
    });

    let mark = move || match ui.theme.get() {
        Theme::Night => "logo/mark/wameedh-mark-ondark.svg",
        Theme::Frostlight => "logo/mark/wameedh-mark-onlight.svg",
    };

    #[cfg(debug_assertions)]
    if window()
        .location()
        .hash()
        .is_ok_and(|h| h.starts_with("#gallery"))
    {
        return view! { <main id="app"><crate::gallery::Gallery /></main> }.into_any();
    }
    // `#launch-360` (debug builds) holds the launch flash at 360 ms, to compare with
    // the Figma frame of that moment.
    #[cfg(debug_assertions)]
    if let Some(ms) = window().location().hash().ok().and_then(|h| {
        h.strip_prefix("#launch-")
            .and_then(|m| m.parse::<u32>().ok())
    }) {
        let held = format!("--held: -{ms}ms");
        return view! { <main id="app" class="held" style=held><Launch on_done=Callback::new(|_| ()) /></main> }.into_any();
    }

    // P0.01 first, then the screens after it as they are built.
    let launched = RwSignal::new(false);
    view! {
        <main id="app">
            <Show
                when=move || launched.get()
                fallback=move || view! { <Launch on_done=Callback::new(move |_| launched.set(true)) /> }
            >
                <img class="root-mark" src=mark alt=move || t(ui.lang.get(), "app-name", None) />
            </Show>
        </main>
    }
    .into_any()
}
