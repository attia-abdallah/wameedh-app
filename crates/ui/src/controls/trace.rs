//! The PCB trace, the only place copper appears (decided 7 Dec). For now the "cold
//! solder joint" of P0.03 (Figma 26:477): a 2 px copper trace from a pad, stepping up
//! at 45 degrees, that stops short of a muted via whose ring never closed. Drawn from
//! the Figma vectors, 300 by 120; it mirrors in Arabic, as in Figma.

use leptos::prelude::*;

#[component]
pub fn ColdJoint() -> impl IntoView {
    view! {
        <svg class="cold-joint" viewBox="0 0 300 120" width="300" height="120" aria-hidden="true">
            <path class="trace-line" d="M10 60 L120 60 L150 30 L222 30" />
            <circle class="trace-pad" cx="10" cy="60" r="6" />
            <path class="trace-open" d="M 252 30 C 252 33.13 250.94 36.17 249.01 38.64 C 247.08 41.1 244.37 42.84 241.33 43.59 C 238.29 44.33 235.08 44.04 232.23 42.74 C 229.37 41.45 227.04 39.24 225.59 36.47 C 224.14 33.69 223.66 30.51 224.24 27.43 C 224.81 24.35 226.4 21.55 228.75 19.48 C 231.1 17.41 234.08 16.19 237.21 16.01 C 240.33 15.83 243.43 16.71 246 18.5" />
            <circle class="trace-open" cx="238" cy="30" r="5" />
        </svg>
    }
}

/// P8.08 (395:35828): routed half way, then dashes to the pad it will reach.
#[component]
pub fn HalfRouted() -> impl IntoView {
    view! {
        <svg class="cold-joint" viewBox="0 0 300 120" width="300" height="120" aria-hidden="true">
            <path class="trace-line" d="M10 60 L120 60 L150 30" />
            <circle class="trace-pad" cx="10" cy="60" r="6" />
            <path class="trace-planned" d="M156 30 L228 30" />
            <circle class="trace-pad" cx="238" cy="30" r="6" />
        </svg>
    }
}
