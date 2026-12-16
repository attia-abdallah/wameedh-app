//! List row (Figma 14:117). Rows sit in a surface card with hairline dividers
//! (`ListCard`); 56 minimum height. Metadata in the caption is joined with commas,
//! never middle dots. Kinds: navigation (chevron), value (current value at the end),
//! switch, and destructive (the title in the error colour).

use leptos::prelude::*;

use super::Switch;
use crate::icons::{Icon, IconView};

#[component]
pub fn ListCard(children: Children) -> impl IntoView {
    view! { <div class="list-card">{children()}</div> }
}

/// What sits at the end of a row.
pub enum RowEnd {
    Chevron,
    Value(Signal<String>),
    Switch(RwSignal<bool>),
    Nothing,
}

#[component]
pub fn ListRow(
    #[prop(into)] title: Signal<String>,
    #[prop(optional, into)] caption: Option<Signal<String>>,
    #[prop(optional)] destructive: bool,
    /// The row whose detail shows beside the list on PC (raised, as in Figma 27:1264).
    #[prop(optional, into)]
    selected: Signal<bool>,
    end: RowEnd,
    #[prop(optional)] on_click: Option<Callback<()>>,
    /// A mark before the text: P1.12's check for a filled part, cross for a missing one.
    #[prop(optional)]
    lead: Option<Icon>,
    /// P1.12's parts: the title in Body strong, the caption in Label regular.
    #[prop(optional)]
    strong: bool,
) -> impl IntoView {
    let (title_class, caption_class) = if strong {
        ("row-title t-body-strong", "row-caption t-label-regular")
    } else {
        ("row-title t-body", "row-caption t-caption")
    };
    let text = view! {
        {lead.map(|i| view! {
            <span class="row-lead" class:row-lead-done=i == Icon::Check><IconView icon=i size=20 /></span>
        })}
        <span class="row-text">
            <span class=title_class class:row-destructive=destructive>{title}</span>
            {caption.map(|c| view! { <span class=caption_class>{c}</span> })}
        </span>
    };
    match end {
        RowEnd::Switch(on) => view! {
            <div class="row">
                {text}
                <Switch on=on label=title />
            </div>
        }
        .into_any(),
        end => {
            let end = match end {
                RowEnd::Chevron => {
                    Some(view! { <IconView icon=Icon::Chevron size=20 /> }.into_any())
                }
                RowEnd::Value(v) => {
                    Some(view! { <span class="row-value t-body">{v}</span> }.into_any())
                }
                _ => None,
            };
            view! {
                <button type="button" class="row row-button"
                    class:row-selected=move || selected.get()
                    aria-current=move || selected.get().then_some("true")
                    on:click=move |_| if let Some(cb) = on_click { cb.run(()) }>
                    {text}
                    {end}
                </button>
            }
            .into_any()
        }
    }
}
