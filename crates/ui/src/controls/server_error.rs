//! The message above a form when the server failed (Figma "error, server" and "error,
//! code not sent" on P0.10, P0.11, P0.12 and P0.14, 12 Dec): the error tint, the alert
//! icon, and words that say the fault is ours and trying again is safe, with the code.

use leptos::prelude::*;
use wameedh_core::ErrorCode;

use crate::app::Ui;
use crate::i18n::t;
use crate::icons::{Icon, IconView};

#[component]
pub fn ServerError(
    /// Nothing shows while it is `None`.
    #[prop(into)]
    code: Signal<Option<ErrorCode>>,
    /// The screen's own words for N-500, the code email that didn't go out.
    not_sent: &'static str,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    move || {
        code.get().map(|c| {
            let text = move || {
                let lang = ui.lang.get();
                if c == ErrorCode::N500 {
                    t(lang, not_sent, None)
                } else {
                    let mut args = fluent_bundle::FluentArgs::new();
                    args.set("code", c.as_str());
                    t(lang, "server-error", Some(&args))
                }
            };
            view! {
                <p class="form-message form-message-error t-label-regular" role="alert">
                    <IconView icon=Icon::Alert size=18 />
                    <span>{text}</span>
                </p>
            }
        })
    }
}
