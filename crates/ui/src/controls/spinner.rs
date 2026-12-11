//! The spinner inside a loading button (Figma `Spinner`, 11:13): a 16 px ring,
//! stroke 2, an arc of 4.4 rad with round caps, in the button's text colour.

use leptos::prelude::*;

#[component]
pub fn Spinner() -> impl IntoView {
    // Ring centred in 16 px with a 2 px stroke drawn inside: radius 7.
    // The arc is 4.4 rad of 2π: 7 × 4.4 = 30.8 of a 43.98 circumference.
    view! {
        <svg class="spinner" width="16" height="16" viewBox="0 0 16 16" fill="none" aria-hidden="true">
            <circle cx="8" cy="8" r="7" stroke="currentColor" stroke-width="2"
                stroke-linecap="round" stroke-dasharray="30.8 44" />
        </svg>
    }
}
