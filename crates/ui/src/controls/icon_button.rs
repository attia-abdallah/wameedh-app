//! Icon button (Figma 11:79): a 48 by 48 touch target with a 24 px icon. Over photos
//! it sits on a solid dark plate (`--photo-plate`), never a blur.

use leptos::prelude::*;

use crate::icons::{Icon, IconView};

#[component]
pub fn IconButton(
    icon: Icon,
    /// Said by screen readers and shown as the tooltip on PC.
    #[prop(into)]
    label: Signal<String>,
    #[prop(optional)] on_photo: bool,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional)] on_click: Option<Callback<()>>,
) -> impl IntoView {
    view! {
        <button
            type="button"
            class="icon-btn"
            class:icon-btn-photo=on_photo
            disabled=move || disabled.get()
            aria-label=move || label.get()
            title=move || label.get()
            on:click=move |_| if let Some(cb) = on_click { cb.run(()) }
        >
            <IconView icon=icon />
        </button>
    }
}
