//! Switch (Figma 14:56): a 46 by 28 track, knob 22. Off: raised track with a stroke
//! and a muted knob at the start. On: accent track, on-accent knob at the end.

use leptos::prelude::*;

#[component]
pub fn Switch(
    on: RwSignal<bool>,
    #[prop(into)] label: Signal<String>,
    #[prop(optional, into)] disabled: Signal<bool>,
) -> impl IntoView {
    view! {
        <button
            type="button"
            role="switch"
            class="switch"
            aria-checked=move || if on.get() { "true" } else { "false" }
            aria-label=move || label.get()
            disabled=move || disabled.get()
            on:click=move |_| on.update(|v| *v = !*v)
        >
            <span class="switch-knob" aria-hidden="true"></span>
        </button>
    }
}
