//! Skeletons (Figma 17:182): static raised blocks shaped like the content that is
//! loading. No shimmer, no loop.

use leptos::prelude::*;

/// Stands in for a two-line list row.
#[component]
pub fn SkeletonRow() -> impl IntoView {
    view! {
        <div class="sk-row" aria-hidden="true">
            <span class="sk sk-line-1"></span>
            <span class="sk sk-line-2"></span>
        </div>
    }
}

/// Stands in for a card with a picture, a title and a line.
#[component]
pub fn SkeletonCard() -> impl IntoView {
    view! {
        <div class="sk-card" aria-hidden="true">
            <span class="sk sk-picture"></span>
            <span class="sk sk-title"></span>
            <span class="sk sk-line"></span>
        </div>
    }
}
