//! Section header (Figma 14:118): a sentence-case headline over a group, with an
//! optional quiet action at the end ("See all"). Never an uppercase eyebrow.

use leptos::prelude::*;

#[component]
pub fn SectionHeader(
    #[prop(into)] title: Signal<String>,
    /// The action's label, such as "See all", and what it does.
    #[prop(optional, into)]
    action: Option<Signal<String>>,
    #[prop(optional)] on_action: Option<Callback<()>>,
) -> impl IntoView {
    view! {
        <div class="section-header">
            <h2 class="t-headline">{title}</h2>
            {action.map(|label| view! {
                <button type="button" class="section-action t-label"
                    on:click=move |_| if let Some(cb) = on_action { cb.run(()) }>{label}</button>
            })}
        </div>
    }
}
