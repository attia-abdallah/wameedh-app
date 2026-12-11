//! P0.02 First opening (Figma 26:312 phone, 26:363 not ticked, 26:412 PC; Arabic
//! 26:607 and 26:707, French 470:111995). The only prompt in the app (CLAUDE.md, "No
//! consent prompts"): pick the language, agree to the terms, continue. Choosing a
//! language changes the screen at once. Continue stays disabled until the box is
//! ticked; the box right above it is the reason. The terms link goes to P0.03 (a 404
//! page for now).

use leptos::prelude::*;
use wameedh_core::Lang;

use crate::app::Ui;
use crate::controls::{Button, Checkbox, Lockup};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::prefs;

const LANGS: [Lang; 3] = [Lang::En, Lang::Fr, Lang::Ar];

#[component]
pub fn FirstOpening(on_done: Callback<()>, on_terms: Callback<()>) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |id: &'static str| Signal::derive(move || t(ui.lang.get(), id, None));
    let agreed = RwSignal::new(false);
    let pick = move |l: Lang| {
        ui.lang.set(l);
        prefs::store_lang(l);
    };

    // Phone: a list of the three languages. PC: three segments in the panel. Each name
    // carries its own `lang` for screen readers, on an inner span so it keeps the size
    // of the text around it, as in Figma.
    let list = LANGS
        .map(|l| {
            view! {
                <button type="button" class="lang-option t-body" aria-pressed=move || if ui.lang.get() == l { "true" } else { "false" }
                    on:click=move |_| pick(l)>
                    <span lang=l.tag()>{l.native_name()}</span>
                    <Show when=move || ui.lang.get() == l>
                        <IconView icon=Icon::Check />
                    </Show>
                </button>
            }
        })
        .collect_view();
    let segments = LANGS
        .map(|l| {
            view! {
                <button type="button" class="lang-seg t-label" aria-pressed=move || if ui.lang.get() == l { "true" } else { "false" }
                    on:click=move |_| pick(l)>
                    <span lang=l.tag()>{l.native_name()}</span>
                </button>
            }
        })
        .collect_view();

    view! {
        <div class="first">
            <div class="first-panel">
                <Lockup bilingual=true />
                <h1 class="first-title t-title">{tr("first-title")}</h1>
                <p class="first-body t-body">{tr("first-body")}</p>
                <div class="first-langs" role="group" aria-label=tr("first-language")>
                    <p class="first-label t-label" aria-hidden="true">{tr("first-language")}</p>
                    <div class="lang-list">{list}</div>
                    <div class="lang-segs">{segments}</div>
                </div>
                <div class="first-fill"></div>
                <div class="first-terms">
                    <Checkbox checked=agreed label=Signal::derive(move || format!("{}{}", t(ui.lang.get(), "first-agree", None), t(ui.lang.get(), "first-terms", None))) />
                    <p class="t-body">
                        {tr("first-agree")}
                        <a href="#" class="first-link" on:click=move |ev| { ev.prevent_default(); on_terms.run(()) }>{tr("first-terms")}</a>
                    </p>
                </div>
                <Button label=tr("first-continue") disabled=Signal::derive(move || !agreed.get())
                    on_click=Callback::new(move |_| { prefs::store_lang(ui.lang.get_untracked()); prefs::store_agreed(); on_done.run(()) }) />
            </div>
        </div>
    }
}
