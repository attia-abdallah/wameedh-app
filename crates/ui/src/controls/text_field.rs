//! Text field (Figma 13:53). The label sits above, never a placeholder inside. 48 high,
//! raised fill, control radius. Helper or error below in caption; an error says what
//! happened and what to do, with an alert icon in the field. A locked answer shows a
//! lock, its text in the copy colour, and below it who can change it.

use leptos::prelude::*;

use crate::icons::{Icon, IconView};

/// A page-unique id, so labels and helpers point at their field.
pub(crate) fn next_id(prefix: &str) -> String {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static N: AtomicUsize = AtomicUsize::new(0);
    format!("{prefix}-{}", N.fetch_add(1, Ordering::Relaxed))
}

#[component]
pub fn TextField(
    #[prop(into)] label: Signal<String>,
    value: RwSignal<String>,
    /// Caption under the field when nothing is wrong.
    #[prop(optional, into)]
    helper: Option<Signal<String>>,
    /// When set, the field shows the error border and icon, and this caption.
    #[prop(optional, into)]
    error: Signal<Option<String>>,
    /// When set, the answer is locked: shown read-only, with this caption.
    #[prop(optional, into)]
    locked: Option<Signal<String>>,
    #[prop(optional, into)] disabled: Signal<bool>,
    /// `text`, `email`, `tel`, `password` and so on.
    #[prop(optional)]
    kind: Option<&'static str>,
    #[prop(optional)] inputmode: Option<&'static str>,
    #[prop(optional)] autocomplete: Option<&'static str>,
) -> impl IntoView {
    let id = next_id("field");
    let note_id = format!("{id}-note");
    let has_error = move || error.with(Option::is_some);
    let note = move || {
        if let Some(l) = locked {
            return Some(l.get());
        }
        error.get().or_else(|| helper.map(|h| h.get()))
    };

    let control = match locked {
        Some(_) => view! {
            <div class="field-box field-locked">
                <span id=id.clone() class="field-value t-body" aria-readonly="true">{move || value.get()}</span>
                <IconView icon=Icon::Lock size=20 />
            </div>
        }
        .into_any(),
        None => view! {
            <div class="field-box" class:field-error=has_error>
                <input
                    id=id.clone()
                    class="field-input t-body"
                    type=kind.unwrap_or("text")
                    inputmode=inputmode
                    autocomplete=autocomplete
                    prop:value=move || value.get()
                    on:input=move |ev| value.set(event_target_value(&ev))
                    disabled=move || disabled.get()
                    aria-invalid=move || has_error().then_some("true")
                    aria-describedby=note_id.clone()
                />
                <Show when=has_error>
                    <IconView icon=Icon::Alert size=20 />
                </Show>
            </div>
        }
        .into_any(),
    };

    view! {
        <div class="field" class:field-disabled=move || disabled.get()>
            <label class="field-label t-label" for=id>{label}</label>
            {control}
            <Show when=move || note().is_some()>
                <p id=note_id.clone() class="field-note t-caption" class:field-note-error=has_error>
                    {note}
                </p>
            </Show>
        </div>
    }
}
