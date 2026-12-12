//! Select (Figma 13:138): a field with a chevron at the end. The list itself is the
//! platform's own picker. Nothing chosen shows an empty box, never placeholder text.

use leptos::prelude::*;

use super::text_field::next_id;
use crate::icons::{Icon, IconView};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectOption {
    pub value: String,
    pub label: String,
}

#[component]
pub fn Select(
    #[prop(into)] label: Signal<String>,
    #[prop(into)] options: Signal<Vec<SelectOption>>,
    /// The chosen option's value; empty when nothing is chosen.
    value: RwSignal<String>,
    #[prop(optional, into)] error: Signal<Option<String>>,
    /// The answer will lock once saved: a small lock after the label.
    #[prop(optional)]
    locks: bool,
) -> impl IntoView {
    let id = next_id("select");
    let note_id = format!("{id}-note");
    let has_error = move || error.with(Option::is_some);
    view! {
        <div class="field">
            <label class="field-label t-label" for=id.clone()>
                {label}
                {locks.then(|| view! { <IconView icon=Icon::LockOpen size=16 /> })}
            </label>
            <div class="field-box field-select" class:field-error=has_error>
                <select
                    id=id
                    class="field-input t-body"
                    aria-invalid=move || has_error().then_some("true")
                    aria-describedby=note_id.clone()
                    on:change=move |ev| value.set(event_target_value(&ev))
                    prop:value=move || value.get()
                >
                    <option value="" hidden=true></option>
                    <For each=move || options.get() key=|o| o.value.clone() let:o>
                        <option value=o.value.clone()>{o.label.clone()}</option>
                    </For>
                </select>
                <IconView icon=Icon::ChevronDown size=20 />
            </div>
            <Show when=has_error>
                <p id=note_id.clone() class="field-note t-caption field-note-error">{move || error.get()}</p>
            </Show>
        </div>
    }
}
