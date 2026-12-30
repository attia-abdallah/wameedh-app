//! P8.08 Alumni (Figma 395:35828 phone, 395:35853 PC; Arabic 395:35897, French 471:698718):
//! "We're working on it", the trace routed half way (R135). What the page will be is the
//! vision's 6.6, later. Its row in Club comes with Club's own page, in phase 6.

use leptos::prelude::*;

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, HalfRouted};
use crate::i18n::t;

#[component]
pub fn Alumni(on_back: Callback<()>) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |id: &'static str| Signal::derive(move || t(ui.lang.get(), id, None));
    view! {
        <div class="not-found">
            <HalfRouted />
            <h1 class="t-title">{tr("alumni-title")}</h1>
            <p class="t-body">{tr("alumni-body")}</p>
            <Button label=tr("go-back") kind=ButtonKind::Secondary on_click=on_back />
        </div>
    }
}
