//! One person's certificate as it is now: drawn here when it is on the club's standard page,
//! else the server's picture of it, which is what gets printed.

use std::collections::HashMap;

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_supa::certificates::{Layout, Zone};
use wameedh_supa::given::Shown;

use crate::app::Ui;
use crate::i18n::t;
use crate::screens::certificate_sheet::{CertificateSheet, Look, Words, month_words};
use crate::shared::load::Load;

/// The pictures asked for, by certificate and version.
pub type Pictures = RwSignal<HashMap<String, Load<String>>>;

/// On the standard page, with nothing of its own but its words.
pub fn drawn_here(now: &Shown) -> bool {
    now.design.is_none() && now.layout.is_none() && now.drawn.is_none()
}

/// Another version of a certificate is another picture.
pub fn picture_key(id: &str, now: &Shown) -> String {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut h = DefaultHasher::new();
    serde_json::to_string(now).unwrap_or_default().hash(&mut h);
    format!("{id} {:x}", h.finish())
}

/// The standard page, saying what this person did.
pub fn layout_of(now: &Shown) -> Layout {
    match &now.line {
        Some(line) => saying(&Layout::standard(), line),
        None => Layout::standard(),
    }
}

/// A page with its line saying this, as the server prints it.
pub fn saying(layout: &Layout, line: &str) -> Layout {
    let mut v = serde_json::to_value(layout).unwrap_or_default();
    wameedh_words::certificate::say(&mut v, line);
    serde_json::from_value(v).unwrap_or_else(|_| layout.clone())
}

/// The zone that says what the person did.
pub fn line_zone(layout: &Layout) -> Option<&Zone> {
    let v = serde_json::to_value(layout).ok()?;
    layout.zones.get(wameedh_words::certificate::line_at(&v)?)
}

pub fn words_of(code: &str, now: &Shown) -> Words {
    Words {
        name: now.name.clone(),
        workshop: now.about.clone(),
        month: month_words(&now.month),
        role: now.role.clone(),
        team: String::new(),
        president: now.president.clone().unwrap_or_default(),
        code: code.to_string(),
    }
}

/// Whether the name takes a second line on the standard page. None when nothing here can
/// measure it.
pub fn on_two_lines(now: &Shown) -> bool {
    use wasm_bindgen::JsCast;
    if !drawn_here(now) {
        return false;
    }
    let layout = Layout::standard();
    let Some(z) = layout.zone("name") else {
        return false;
    };
    let pen = document()
        .create_element("canvas")
        .ok()
        .and_then(|c| c.dyn_into::<web_sys::HtmlCanvasElement>().ok())
        .and_then(|c| c.get_context("2d").ok().flatten())
        .and_then(|c| c.dyn_into::<web_sys::CanvasRenderingContext2d>().ok());
    pen.is_some_and(|pen| {
        pen.set_font(&format!(
            "{} {}px \"IBM Plex Sans\", \"IBM Plex Sans Arabic\"",
            z.weight, z.size
        ));
        pen.measure_text(&now.name)
            .is_ok_and(|m| m.width() > z.w - 2.0 * z.inset)
    })
}

#[component]
pub fn CertificatePaper(
    id: String,
    code: String,
    now: Shown,
    pictures: Pictures,
    /// Asks for its picture, by its id and the picture's key.
    on_picture: Callback<(String, String)>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let label = {
        let name = now.name.clone();
        Signal::derive(move || {
            let mut a = FluentArgs::new();
            a.set("name", name.clone());
            t(ui.lang.get(), "cc-of", Some(&a))
        })
    };
    if drawn_here(&now) {
        return view! {
            <CertificateSheet layout=layout_of(&now) look=Look::default() words=words_of(&code, &now) label=label />
        }
        .into_any();
    }
    let key = picture_key(&id, &now);
    if pictures.with_untracked(|p| !matches!(p.get(&key), Some(Load::Ready(_) | Load::Loading))) {
        on_picture.run((id, key.clone()));
    }
    let shown = Memo::new(move |_| {
        pictures.with(|p| match p.get(&key) {
            Some(Load::Ready(src)) => Load::Ready(src.clone()),
            Some(Load::Error(code)) => Load::Error(code.clone()),
            _ => Load::Loading,
        })
    });
    view! {
        <div class="cert">
            {move || match shown.get() {
                Load::Ready(src) => view! { <img class="cert-picture" src=src alt=label /> }.into_any(),
                Load::Loading => view! { <span class="cert-paper cc-paper-waits" aria-busy="true"></span> }.into_any(),
                Load::Error(code) => {
                    let mut a = FluentArgs::new();
                    a.set("code", code);
                    view! { <p class="cert-paper cc-paper-none t-body" role="alert">{t(ui.lang.get(), "cc-picture-failed", Some(&a))}</p> }.into_any()
                }
            }}
        </div>
    }
    .into_any()
}
