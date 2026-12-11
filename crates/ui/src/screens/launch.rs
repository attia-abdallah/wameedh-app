//! P0.01 Launch (Figma 26:203 0 ms, 26:223 360 ms, 26:244 full, 26:264 reduce motion,
//! 26:285 PC). The one time at launch the bulb lights up (identity guide, "The flash";
//! vision rule 11): 900 ms, once. The mark sits at Muted for 120 ms, brightens to Ink
//! by 360 ms while a mineral blue halo (220 wide, blurred) peaks at 35% and fades out
//! by 900 ms; it ends as the plain mark. With Reduce Motion the mark shows in Ink at
//! once and there is no halo. Then `on_done` moves on.
//!
//! The mark is the master file `identity/logo/mark`, drawn through a mask so only its
//! colour changes; it is never redrawn.

use leptos::prelude::*;
use std::time::Duration;

const FLASH_MS: u64 = 900;

#[component]
pub fn Launch(on_done: Callback<()>) -> impl IntoView {
    set_timeout(move || on_done.run(()), Duration::from_millis(FLASH_MS));
    view! {
        <div class="launch flash" role="img" aria-label="Wameedh">
            <div class="launch-stage">
                <span class="halo" aria-hidden="true"></span>
                <span class="mark launch-mark" aria-hidden="true"></span>
            </div>
        </div>
    }
}
