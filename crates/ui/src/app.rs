//! The app root: language, direction and theme on `<html>`, then the screens.
//! Screens are built one by one from the Figma frames (docs/build-ledger.md); until
//! P0.01 is built, the root shows the plain mark the launch flash ends on.

use leptos::prelude::*;
use wameedh_core::Lang;

use crate::i18n::t;
use crate::prefs::{self, Theme};
use crate::screens::first_opening::FirstOpening;
use crate::screens::launch::Launch;
use crate::screens::not_found::NotFound;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
    Launch,
    FirstOpening,
    /// P0.03, opened from the terms link of P0.02.
    Terms,
    App,
}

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
    // `#first` (debug builds) opens P0.02 straight away; `#first-ar-day` and the like
    // pick the language and theme, and `-phone` the 393 wide frame.
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#first").map(str::to_string))
    {
        for part in rest.split('-').skip(1) {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        return view! { <main id="app"><FirstOpening on_done=Callback::new(|_| ()) on_terms=Callback::new(|_| ()) /></main> }.into_any();
    }
    // `#notfound-ar-day` (debug builds) opens P0.03; `-phone` lays it out 393 wide.
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#notfound").map(str::to_string))
    {
        for part in rest.split('-').skip(1) {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        return view! { <main id="app"><NotFound on_back=Callback::new(|_| ()) /></main> }
            .into_any();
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

    // P0.01 first; P0.02 until the terms are agreed on this device; then the app
    // (the shell, P0.04 and P0.05, comes next; until then the plain mark).
    let stage = RwSignal::new(Stage::Launch);
    // Changes only when entering or leaving P0.02 (with its terms page), or the app.
    let part = Memo::new(move |_| match stage.get() {
        Stage::Terms => Stage::FirstOpening,
        other => other,
    });
    let after_launch = move || {
        if prefs::agreed() {
            Stage::App
        } else {
            Stage::FirstOpening
        }
    };
    view! {
        <main id="app">
            {move || match part.get() {
                // P0.02 stays mounted under the terms page, so the tick survives Go back.
                Stage::FirstOpening | Stage::Terms => view! {
                    <div style:display=move || if stage.get() == Stage::Terms { "none" } else { "contents" }>
                        <FirstOpening on_done=Callback::new(move |_| stage.set(Stage::App))
                            on_terms=Callback::new(move |_| stage.set(Stage::Terms)) />
                    </div>
                    <Show when=move || stage.get() == Stage::Terms>
                        <NotFound on_back=Callback::new(move |_| stage.set(Stage::FirstOpening)) />
                    </Show>
                }.into_any(),
                Stage::Launch => view! {
                    <Launch on_done=Callback::new(move |_| stage.set(after_launch())) />
                }.into_any(),
                Stage::App => view! { <img class="root-mark" src=mark alt=move || t(ui.lang.get(), "app-name", None) /> }.into_any(),
            }}
        </main>
    }
    .into_any()
}
