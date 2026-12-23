//! The logo, from the identity files (never redrawn, never retyped). The small mark
//! (24 px and below: the bulb, the centre trace and its via) is drawn in the text
//! colour; the lockups are the outlined files in `identity/wordmark/`.

use leptos::prelude::*;
use wameedh_core::Lang;

use crate::app::Ui;
use crate::prefs::Theme;

/// `identity/logo/small-mark/wameedh-small-black.svg`, in `currentColor`.
#[component]
pub fn SmallMark(#[prop(optional, into)] label: Option<String>) -> impl IntoView {
    let hidden = label.is_none().then_some("true");
    view! {
        <svg class="small-mark" width="24" height="24" viewBox="0 0 24 24" role=label.as_ref().map(|_| "img")
            aria-label=label aria-hidden=hidden>
            <g fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                <path d="M8.7 16C6.7 13.4 4.5 11.2 4.5 8.5a7.5 7.5 0 0 1 15 0c0 2.7-2.2 4.9-4.2 7.5" />
                <path d="M12 16v-4.6" />
                <path d="M9 18.8h6M10.4 21.6h3.2" />
            </g>
            <circle cx="12" cy="10.4" r="1.6" fill="currentColor" />
        </svg>
    }
}

/// The horizontal lockup (mark and WAMEEDH, or mark and وميض in Arabic), or with
/// `bilingual` the mark with WAMEEDH over وميض.
#[component]
pub fn Lockup(#[prop(optional)] bilingual: bool) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let src = move || {
        let kind = if bilingual {
            "bilingual"
        } else if ui.lang.get() == Lang::Ar {
            "arabic"
        } else {
            "horizontal"
        };
        let on = match ui.theme.get() {
            Theme::Night => "ondark",
            Theme::Frostlight => "onlight",
        };
        format!("/wordmark/lockup-{kind}-{on}.svg")
    };
    let alt = move || {
        if ui.lang.get() == Lang::Ar {
            "وميض"
        } else {
            "Wameedh"
        }
    };
    // The size is known before the file arrives (from each lockup's viewBox at 35.2 high),
    // so the row never jumps when it loads.
    let width = move || {
        if bilingual {
            "229.666"
        } else if ui.lang.get() == Lang::Ar {
            "91.593"
        } else {
            "196.526"
        }
    };
    let height = if bilingual { "55.754" } else { "35.2" };
    // P0.44: when the app admin picked a font for the club name, the mark and the name
    // typed in it; the drawn wordmark otherwise (and always in the bilingual lockup).
    let typed = use_context::<crate::fonts::ClubNameFont>()
        .map(|c| c.0)
        .filter(|_| !bilingual);
    move || {
        match typed.and_then(|t| t.get()) {
        Some((latin, arabic)) => {
            let ar = ui.lang.get() == Lang::Ar;
            let family = if ar { arabic } else { latin };
            view! {
                <span class="lockup lockup-typed" role="img" aria-label=alt()>
                    <SmallMark />
                    <span class="lockup-name" style=format!("font-family: {family}") aria-hidden="true">
                        {if ar { "وميض" } else { "WAMEEDH" }}
                    </span>
                </span>
            }
            .into_any()
        }
        None => view! { <img class="lockup" class:lockup-bilingual=bilingual src=src alt=alt width=width height=height /> }
            .into_any(),
    }
    }
}
