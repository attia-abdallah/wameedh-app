//! P0.03 404 (Figma 26:462 phone, 26:488 PC; Arabic 74:20202, French 470:112134):
//! "This page has a cold solder joint". The one page for a link or page that doesn't
//! exist (W-404 in docs/error-codes.md), and, for now, where the terms link goes
//! (vision, "First opening", 6 Dec). The back arrow at the top start returns to where the
//! person came from, as on every screen, and Go back as plain text under the code is the
//! fast way for an eye already in the middle (abdallah 12 Dec: A and B merged; the boxed
//! button went). PC has no sidebar here, so it gets the same arrow.

use leptos::prelude::*;

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, ColdJoint, IconButton};
use crate::i18n::t;
use crate::icons::Icon;

#[component]
pub fn NotFound(on_back: Callback<()>) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |id: &'static str| Signal::derive(move || t(ui.lang.get(), id, None));
    view! {
        <nav class="auth-nav not-found-nav">
            <IconButton icon=Icon::Back label=tr("go-back") on_click=on_back />
        </nav>
        <div class="not-found">
            <ColdJoint />
            <h1 class="t-title">{tr("not-found-title")}</h1>
            <p class="t-body">{tr("not-found-body")}</p>
            <p class="not-found-code">{tr("error-word")} " " <span dir="ltr">"W-404"</span></p>
            <Button label=tr("go-back") kind=ButtonKind::Quiet on_click=on_back />
        </div>
    }
}
