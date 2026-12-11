//! Status tag (Figma 11:95). Neutral by default: plain text with an icon. Colour only
//! for a real exception, always with an icon and a word; that is the one signal
//! allowed in a tinted shape. Never a pill, never uppercase.

use leptos::prelude::*;

use crate::icons::{Icon, IconView};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tone {
    #[default]
    Neutral,
    Error,
    Success,
}

#[component]
pub fn StatusTag(
    #[prop(into)] text: Signal<String>,
    /// The icon for a neutral tag (the Figma default is `member`); error and
    /// success always use alert and check.
    #[prop(optional)]
    icon: Option<Icon>,
    #[prop(optional)] tone: Tone,
) -> impl IntoView {
    let (class, icon) = match tone {
        Tone::Neutral => ("tag", icon.unwrap_or(Icon::Member)),
        Tone::Error => ("tag tag-error", Icon::Alert),
        Tone::Success => ("tag tag-success", Icon::Check),
    };
    view! {
        <span class=class>
            <IconView icon=icon size=16 />
            <span class="t-label-regular">{text}</span>
        </span>
    }
}
