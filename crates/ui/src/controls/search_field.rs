//! Search field (Figma 13:118): 48 high, search icon at the start, a muted hint
//! inside (the one field whose hint sits inside: it says what is searched), and a
//! clear button at the end once something is typed.

use leptos::prelude::*;

use crate::icons::{Icon, IconView};

#[component]
pub fn SearchField(
    /// What is searched ("Search workshops"); also the field's accessible name.
    #[prop(into)]
    hint: Signal<String>,
    value: RwSignal<String>,
    /// Said by screen readers for the clear button.
    #[prop(into)]
    clear_label: Signal<String>,
) -> impl IntoView {
    view! {
        <div class="field-box search">
            <IconView icon=Icon::Search size=20 />
            <input
                class="field-input t-body"
                type="search"
                enterkeyhint="search"
                placeholder=move || hint.get()
                aria-label=move || hint.get()
                prop:value=move || value.get()
                on:input=move |ev| value.set(event_target_value(&ev))
            />
            <Show when=move || value.with(|v| !v.is_empty())>
                <button type="button" class="search-clear" aria-label=move || clear_label.get()
                    on:click=move |_| value.set(String::new())>
                    <IconView icon=Icon::Close size=20 />
                </button>
            </Show>
        </div>
    }
}
