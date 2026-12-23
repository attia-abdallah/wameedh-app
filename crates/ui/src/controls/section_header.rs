//! Section header (Figma 14:118): a sentence-case headline over a group, with an
//! optional quiet action at the end ("See all"). Never an uppercase eyebrow.

use crate::icons::{Icon, IconView};
use leptos::prelude::*;

#[component]
pub fn SectionHeader(
    #[prop(into)] title: Signal<String>,
    /// The action's label, such as "See all", and what it does.
    #[prop(optional, into)]
    action: Option<Signal<String>>,
    #[prop(optional)] on_action: Option<Callback<()>>,
    /// The action opens another page: a chevron says so.
    #[prop(optional)]
    opens: bool,
) -> impl IntoView {
    view! {
        <div class="section-header">
            <h2 class="t-headline">{title}</h2>
            {action.map(|label| view! {
                <button type="button" class="section-action t-label"
                    on:click=move |_| if let Some(cb) = on_action { cb.run(()) }>{label}
                    {opens.then(|| view! { <IconView icon=Icon::Chevron size=16 /> })}</button>
            })}
        </div>
    }
}
