//! P5.17 Deleting pictures and videos (you, 23 Dec): one from its page, or several chosen in
//! an album, in All, or among the hidden ones. They leave at once, with Undo for 6 seconds;
//! then the server deletes them, and their files go to the club Drive's trash. Closing the
//! app before that keeps them.

use std::collections::HashSet;

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_supa::media::Tile;

use crate::app::Ui;
use crate::controls::{Button, ButtonKind};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::workshop_management::DeleteStep;

/// Given by the app to every screen that shows pictures.
#[derive(Clone, Copy)]
pub struct Deleting {
    /// Deleted, though the lists read before may still have them.
    pub removed: RwSignal<HashSet<String>>,
    pub note: RwSignal<Option<DeletedPictures>>,
    pub go: Callback<Vec<String>>,
    pub undo: Callback<()>,
}

/// The last ones deleted, or that couldn't be.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeletedPictures {
    pub ids: Vec<String>,
    pub step: DeleteStep,
}

/// Without the deleted ones.
pub fn left(mut tiles: Vec<Tile>) -> Vec<Tile> {
    if let Some(d) = use_context::<Deleting>() {
        d.removed
            .with(|gone| tiles.retain(|x| !gone.contains(&x.id)));
    }
    tiles
}

/// Choosing pictures on a wall.
#[derive(Clone, Copy)]
pub struct Choosing {
    pub on: RwSignal<bool>,
    pub picked: RwSignal<Vec<String>>,
}

impl Choosing {
    /// What isn't shown any more, after a filter, isn't chosen either.
    pub fn new(shown: Signal<Vec<String>>) -> Self {
        let c = Self {
            on: RwSignal::new(false),
            picked: RwSignal::new(Vec::new()),
        };
        Effect::new(move |_| {
            shown.with(|s| {
                if c.picked
                    .with_untracked(|p| p.iter().any(|i| !s.contains(i)))
                {
                    c.picked.update(|p| p.retain(|i| s.contains(i)));
                }
            })
        });
        c
    }

    pub fn toggle(&self, id: &str) {
        self.picked
            .update(|p| match p.iter().position(|x| x == id) {
                Some(at) => {
                    p.remove(at);
                }
                None => p.push(id.to_string()),
            });
    }

    pub fn stop(&self) {
        self.on.set(false);
        self.picked.set(Vec::new());
    }
}

/// Select, or Cancel while choosing.
#[component]
pub fn SelectButton(choosing: Choosing) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let label = Signal::derive(move || {
        let key = if choosing.on.get() {
            "md-select-stop"
        } else {
            "md-select"
        };
        t(ui.lang.get(), key, None)
    });
    let press = Callback::new(move |_| {
        if choosing.on.get_untracked() {
            choosing.stop();
        } else {
            choosing.on.set(true);
        }
    });
    view! { <Button label=label kind=ButtonKind::Quiet on_click=press /> }
}

/// The bar at the end of a wall: what is chosen and Delete, then "3 deleted. Undo", or why
/// they weren't.
#[component]
pub fn SelectBar(
    choosing: Choosing,
    phone: bool,
    /// On a phone, whether the tabs are under it.
    #[prop(optional)]
    tabs: bool,
    /// All that can be chosen here, for Select all.
    #[prop(optional_no_strip)]
    all: Option<Signal<Vec<String>>>,
    /// May delete here.
    #[prop(into)]
    edits: Signal<bool>,
    /// The screen's own button, before Delete (Hidden: Show again).
    #[prop(optional_no_strip)]
    own: Option<ViewFn>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let deleting = use_context::<Deleting>();
    let counted = move |key: &str, n: usize| {
        let mut a = FluentArgs::new();
        a.set("n", n as u32);
        t(ui.lang.get(), key, Some(&a))
    };
    let some = Memo::new(move |_| choosing.picked.with(|p| !p.is_empty()));
    let choose = move || {
        let own = own.clone();
        view! {
            <span class="t-label" role="status">{move || counted("rv-selected", choosing.picked.with(Vec::len))}</span>
            {all.map(|all| view! {
                <Button label=tr("md-select-all") kind=ButtonKind::Quiet
                    on_click=Callback::new(move |_| choosing.picked.set(all.get_untracked())) />
            })}
            <Show when=move || some.get()>
                {own.as_ref().map(ViewFn::run)}
                {deleting.filter(|_| edits.get()).map(|d| view! {
                    <Button label=tr("pq-delete") kind=ButtonKind::Secondary on_click=Callback::new(move |_| {
                        let ids = choosing.picked.get_untracked();
                        choosing.stop();
                        d.go.run(ids);
                    }) />
                })}
            </Show>
        }
        .into_any()
    };
    let note = move || {
        let d = deleting?;
        let last = d.note.get()?;
        match last.step {
            DeleteStep::Undo => Some(
                view! {
                    <span class="t-label" role="status">{counted("md-deleted", last.ids.len())}</span>
                    <Button label=tr("settings-undo") kind=ButtonKind::Quiet on_click=d.undo />
                }
                .into_any(),
            ),
            DeleteStep::Gone => None,
            DeleteStep::Failed(code) => {
                let mut a = FluentArgs::new();
                a.set("n", last.ids.len() as u32);
                a.set("code", code.as_str());
                Some(
                    view! {
                        <p class="form-message form-message-error t-label-regular" role="alert">
                            <IconView icon=Icon::Alert size=18 />
                            <span>{t(ui.lang.get(), "md-not-deleted", Some(&a))}</span>
                        </p>
                    }
                    .into_any(),
                )
            }
        }
    };
    let choosing_now = Memo::new(move |_| choosing.on.get() || some.get());
    let class = match (phone, tabs) {
        (false, _) => "select-bar select-bar-pc",
        (true, true) => "select-bar select-bar-phone select-bar-tabs",
        (true, false) => "select-bar select-bar-phone",
    };
    move || {
        let inside = if choosing_now.get() {
            Some(choose())
        } else {
            note()
        }?;
        Some(view! {
            {phone.then(|| view! { <div class="select-bar-room"></div> })}
            <div class=class>{inside}</div>
        })
    }
}

/// Debug pages: deleting works on the sample pictures, without a server.
#[cfg(debug_assertions)]
pub fn debug_deleting(step: Option<DeleteStep>) -> Deleting {
    let removed = RwSignal::new(HashSet::new());
    let note = RwSignal::new(step.map(|step| DeletedPictures {
        ids: vec!["a".into(), "b".into(), "c".into()],
        step,
    }));
    let d = Deleting {
        removed,
        note,
        go: Callback::new(move |ids: Vec<String>| {
            removed.update(|r| r.extend(ids.iter().cloned()));
            note.set(Some(DeletedPictures {
                ids,
                step: DeleteStep::Undo,
            }));
        }),
        undo: Callback::new(move |_| {
            removed.set(HashSet::new());
            note.set(None);
        }),
    };
    provide_context(d);
    d
}
