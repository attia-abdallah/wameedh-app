//! State block (Figma 17:226): empty, error, offline, blocked and no power. A 32 px
//! muted icon, a headline, a line of copy that says what happened and what to do, and
//! at most one action under it. Never blame the connection unless it is the connection.

use leptos::prelude::*;

use crate::icons::{Icon, IconView};

#[component]
pub fn StateBlock(
    icon: Icon,
    #[prop(into)] title: Signal<String>,
    #[prop(into)] body: Signal<String>,
    /// The one action, usually a `Button`.
    #[prop(optional)]
    action: Option<Children>,
) -> impl IntoView {
    view! {
        <div class="state-block">
            <IconView icon=icon size=32 />
            <h2 class="t-headline">{title}</h2>
            <p class="t-body">{body}</p>
            {action.map(|a| view! { <div class="state-block-action">{a()}</div> })}
        </div>
    }
}
