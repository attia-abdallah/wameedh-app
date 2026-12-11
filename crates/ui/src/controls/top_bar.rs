//! Top bar (Figma 14:134). At rest the large title sits under a 52 high bar with the
//! screen's actions at the end. Once the large title has scrolled under the bar, the
//! title shows in the bar (headline) and the bar turns to glass with a hairline: one
//! of the two blurs a screen may have.

use leptos::ev;
use leptos::prelude::*;

#[component]
pub fn TopBar(
    #[prop(into)] title: Signal<String>,
    /// Icon buttons at the end of the bar.
    #[prop(optional)]
    actions: Option<Children>,
    /// Something at the start of the bar, such as a back button.
    #[prop(optional)]
    leading: Option<Children>,
) -> impl IntoView {
    let large = NodeRef::<leptos::html::H1>::new();
    let bar = NodeRef::<leptos::html::Div>::new();
    let scrolled = RwSignal::new(false);
    let check = move || {
        if let (Some(t), Some(b)) = (large.get_untracked(), bar.get_untracked()) {
            let under =
                t.get_bounding_client_rect().bottom() <= b.get_bounding_client_rect().bottom();
            if scrolled.get_untracked() != under {
                scrolled.set(under);
            }
        }
    };
    let handle = window_event_listener(ev::scroll, move |_| check());
    on_cleanup(move || handle.remove());

    view! {
        <header class="top-bar" class:top-bar-scrolled=move || scrolled.get()>
            <div class="top-bar-bar" node_ref=bar>
                {leading.map(|l| l())}
                <span class="top-bar-small t-headline" aria-hidden="true">{title}</span>
                {actions.map(|a| a())}
            </div>
        </header>
        <h1 class="top-bar-large t-large-title" node_ref=large>{title}</h1>
    }
}
