//! Checkbox (Figma 14:47): a 48 touch target around a 22 box with the tag radius.
//! Used for the view and edit ticks in the powers editor.

use leptos::prelude::*;

use crate::icons::{Icon, IconView};

#[component]
pub fn Checkbox(
    checked: RwSignal<bool>,
    #[prop(into)] label: Signal<String>,
    #[prop(optional, into)] disabled: Signal<bool>,
) -> impl IntoView {
    view! {
        <label class="check" class:check-disabled=move || disabled.get()>
            <input
                type="checkbox"
                class="check-input"
                aria-label=move || label.get()
                prop:checked=move || checked.get()
                disabled=move || disabled.get()
                on:change=move |ev| checked.set(event_target_checked(&ev))
            />
            <span class="check-box" aria-hidden="true">
                <Show when=move || checked.get()>
                    <IconView icon=Icon::Check size=18 />
                </Show>
            </span>
        </label>
    }
}
