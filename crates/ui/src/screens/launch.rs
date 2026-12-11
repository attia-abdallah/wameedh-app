//! P0.01 Launch (Figma 26:203 0 ms, 26:223 150 ms, 26:244 full, 26:264 reduce motion,
//! 26:285 PC). The one time at launch the bulb lights up, from the filament (identity
//! guide, "The flash"; abdallah picked it 11 Dec): 600 ms, once. The mark sits at Muted;
//! at 90 ms a mineral blue spark lights the via on the centre trace and the light spreads
//! out from it through the glass while the spark fades; it ends as the plain mark. With
//! Reduce Motion the mark is lit at once with no spark. Then `on_done` moves on.
//!
//! The mark is the master file `identity/logo/mark`, drawn twice through a mask (dim
//! underneath, lit on top) so only its colour changes; it is never redrawn. The
//! keyframes come from the identity tokens (`.flash .mark-base`, `.mark-lit`, `.spark`).

use leptos::prelude::*;
use std::time::Duration;

const FLASH_MS: u64 = 600;

#[component]
pub fn Launch(on_done: Callback<()>) -> impl IntoView {
    set_timeout(move || on_done.run(()), Duration::from_millis(FLASH_MS));
    view! {
        <div class="launch flash" role="img" aria-label="Wameedh">
            <div class="launch-mark" aria-hidden="true">
                <span class="mark-base"></span>
                <span class="mark-lit"></span>
                <span class="spark"></span>
            </div>
        </div>
    }
}
