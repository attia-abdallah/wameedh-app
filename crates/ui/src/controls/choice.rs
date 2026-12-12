//! Choice (P0.13 "Are you an IGEE student?", Figma 30:2617): the label, then the options
//! side by side, equal widths, 8 apart. Each is a control-radius box 12/16 in; the
//! chosen one is Raised with a 1.5 Ink line, the others a Stroke line on the page.
//! A radio group for screen readers and arrow keys.

use leptos::prelude::*;

use super::text_field::next_id;
use crate::icons::{Icon, IconView};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChoiceOption {
    pub value: String,
    pub label: String,
}

#[component]
pub fn ChoiceGroup(
    #[prop(into)] label: Signal<String>,
    #[prop(into)] options: Signal<Vec<ChoiceOption>>,
    /// The chosen value; empty when nothing is chosen.
    value: RwSignal<String>,
    #[prop(optional, into)] error: Signal<Option<String>>,
    /// Saved and locked: the options can't be changed.
    #[prop(optional)]
    locked: bool,
    #[prop(optional)] locks: bool,
) -> impl IntoView {
    let id = next_id("choice");
    let label_id = format!("{id}-label");
    let has_error = move || error.with(Option::is_some);
    view! {
        <div class="field">
            <span id=label_id.clone() class="field-label t-label">
                {label}
                {locked
                    .then_some(Icon::Lock)
                    .or(locks.then_some(Icon::LockOpen))
                    .map(|i| view! { <IconView icon=i size=16 /> })}
            </span>
            <div class="choice" role="radiogroup" aria-labelledby=label_id
                aria-invalid=move || has_error().then_some("true")>
                <For each=move || options.get() key=|o| o.value.clone() let:o>
                    {
                        let v = o.value.clone();
                        let v2 = o.value.clone();
                        let chosen = move || value.with(|c| *c == v);
                        view! {
                            <button type="button" role="radio" class="choice-option t-label"
                                class:choice-chosen=chosen.clone()
                                aria-checked=move || if chosen() { "true" } else { "false" }
                                disabled=locked
                                on:click=move |_| value.set(v2.clone())>
                                {o.label.clone()}
                            </button>
                        }
                    }
                </For>
            </div>
            <Show when=has_error>
                <p class="field-note t-caption field-note-error">{move || error.get()}</p>
            </Show>
        </div>
    }
}
