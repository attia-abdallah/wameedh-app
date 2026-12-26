//! Select (Figma 13:138): a field with a chevron at the end. It opens the choice menu
//! (P0.30 "filter open": a menu as wide as the field on PC, a sheet on a phone), never
//! the browser's own list. Nothing chosen shows an empty box, never placeholder text.

use leptos::prelude::*;

use super::menu::{ChoiceMenu, OwnChoice};
use super::text_field::next_id;
use crate::app::Ui;
use crate::icons::{Icon, IconView};
use crate::screens::contacts::comma;
use crate::screens::shell::use_pc;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectOption {
    pub value: String,
    pub label: String,
}

#[component]
pub fn Select(
    #[prop(into)] label: Signal<String>,
    #[prop(into)] options: Signal<Vec<SelectOption>>,
    /// The chosen option's value; empty when nothing is chosen.
    value: RwSignal<String>,
    #[prop(optional, into)] error: Signal<Option<String>>,
    /// The answer will lock once saved: a small lock after the label.
    #[prop(optional)]
    locks: bool,
    /// Several can be picked: `value` holds them joined by `MANY_SEP`, the box lists them.
    #[prop(optional)]
    many: bool,
    /// Picking a row runs this instead of writing `value`, which stays the row ticked.
    #[prop(optional)]
    on_pick: Option<Callback<String>>,
    /// A search field over the rows, with this placeholder; the rows keep their order.
    #[prop(optional, into)]
    search: Option<Signal<String>>,
    /// What is typed there can be added to the choices.
    #[prop(optional)]
    own: Option<OwnChoice>,
    /// What the box says instead of the chosen row's words.
    #[prop(optional, into)]
    shown: Signal<Option<String>>,
    #[prop(optional, into)] disabled: Signal<bool>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let id = next_id("select");
    let note_id = format!("{id}-note");
    let has_error = move || error.with(Option::is_some);
    let open = RwSignal::new(false);
    let pc = use_pc();
    let phone = Signal::derive(move || !pc.get());
    let pairs = Signal::derive(move || {
        options
            .get()
            .into_iter()
            .map(|o| (o.value, o.label))
            .collect::<Vec<_>>()
    });
    let chosen = move || {
        if let Some(s) = shown.get() {
            return s;
        }
        let v = value.get();
        if many {
            let picked = super::menu::split_many(&v);
            return options
                .get()
                .into_iter()
                .filter(|o| picked.contains(&o.value))
                .map(|o| o.label)
                .collect::<Vec<_>>()
                .join(comma(ui.lang.get()));
        }
        options
            .get()
            .into_iter()
            .find(|o| o.value == v)
            .map(|o| o.label)
            .unwrap_or_default()
    };
    view! {
        <div class="field">
            <label class="field-label t-label" for=id.clone()>
                {label}
                {locks.then(|| view! { <IconView icon=Icon::LockOpen size=16 /> })}
            </label>
            <div class="menu-anchor menu-anchor-wide">
                <button
                    type="button"
                    id=id
                    class="field-box field-select t-body"
                    class:field-error=has_error
                    disabled=disabled
                    aria-haspopup="listbox"
                    aria-expanded=move || if open.get() { "true" } else { "false" }
                    aria-invalid=move || has_error().then_some("true")
                    aria-describedby=note_id.clone()
                    on:click=move |_| open.update(|o| *o = !*o)
                >
                    <span class="field-input">{chosen}</span>
                    <IconView icon=Icon::ChevronDown size=20 />
                </button>
                {match (on_pick, search) {
                    (Some(run), _) => view! {
                        <ChoiceMenu title=label options=pairs value=value open=open phone=phone wide=true on_pick=run />
                    }.into_any(),
                    (None, Some(ph)) => view! {
                        <ChoiceMenu title=label options=pairs value=value open=open phone=phone wide=true many=many
                            search=ph still=true own=own />
                    }.into_any(),
                    (None, None) => view! {
                        <ChoiceMenu title=label options=pairs value=value open=open phone=phone wide=true many=many />
                    }.into_any(),
                }}
            </div>
            <Show when=has_error>
                <p id=note_id.clone() class="field-note t-caption field-note-error">{move || error.get()}</p>
            </Show>
        </div>
    }
}
