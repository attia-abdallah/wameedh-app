//! A workshop's options (abdallah, 23 Dec): the ⋯ at the end of its row in Workshop
//! management (935:99873, phone 935:99765; a draft 935:99806; the archive 935:100064) and at
//! the top of its own page in the editor. The same list in both: Send tickets for a draft;
//! Archive or Bring back once it's posted, and Show in Past, ticked while it shows, once
//! it's over; Delete last, which asks first when people applied or it has pictures (927:97518).

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::{ErrorCode, Lang};
use wameedh_supa::workshops::{Draft, Editor, PublishedRow};

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, ChoiceMenu, IconButton, Sheet};
use crate::i18n::t;
use crate::icons::{Icon, IconView};

/// The workshop the options are for, and what decides which ones it has.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Optioned {
    pub id: String,
    pub name: String,
    pub published: bool,
    /// Its last session is over.
    pub done: bool,
    pub archived: bool,
    pub hidden_from_past: bool,
    pub can_send: bool,
    /// May archive, hide and delete it.
    pub can_edit: bool,
    pub applied: u32,
    pub pictures: u32,
}

impl Optioned {
    pub fn draft(d: &Draft) -> Self {
        Self {
            id: d.id.clone(),
            name: d.name.clone(),
            can_send: d.can_send && !d.missing.is_empty(),
            can_edit: d.can_send,
            ..Default::default()
        }
    }

    pub fn published(w: &PublishedRow, archived: bool) -> Self {
        Self {
            id: w.id.clone(),
            name: w.name.clone(),
            published: true,
            done: w.done,
            archived,
            hidden_from_past: w.hidden_from_past,
            can_send: false,
            can_edit: w.can_archive,
            applied: w.applied,
            pictures: w.pictures,
        }
    }

    /// Its own page sends tickets under each missing part, so not from here.
    pub fn editor(e: &Editor) -> Self {
        Self {
            id: e.id.clone(),
            name: e.name.clone(),
            published: e.published,
            done: e.done,
            archived: e.archived,
            hidden_from_past: e.hidden_from_past,
            can_send: false,
            can_edit: e.can_edit,
            applied: e.applied,
            pictures: e.pictures,
        }
    }

    pub fn does(&self) -> Vec<Does> {
        let posted = self.can_edit && self.published;
        [
            self.can_send.then_some(Does::Send),
            (posted && self.done).then_some(Does::Past),
            posted.then_some(if self.archived {
                Does::BringBack
            } else {
                Does::Archive
            }),
            self.can_edit.then_some(Does::Delete),
        ]
        .into_iter()
        .flatten()
        .collect()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Does {
    Send,
    /// Shows it in Past, or hides it.
    Past,
    Archive,
    BringBack,
    Delete,
}

impl Does {
    fn key(self, of: &Optioned) -> &'static str {
        match self {
            Does::Send => "wm-send",
            Does::Past => "wm-in-past",
            Does::Archive => "wm-do-archive",
            Does::BringBack => "wm-bring-back",
            Does::Delete if of.published => "we-delete-posted",
            Does::Delete => "we-delete",
        }
    }
}

/// What was just changed on a workshop, and whether that worked. Undo does the other.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Changed {
    pub id: String,
    pub name: String,
    pub change: Change,
    pub failed: Option<ErrorCode>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    /// Archived (true) or brought back.
    Archive(bool),
    /// Shows in Past (true) or hidden from it.
    Past(bool),
}

impl Change {
    fn other(self) -> Self {
        match self {
            Change::Archive(x) => Change::Archive(!x),
            Change::Past(x) => Change::Past(!x),
        }
    }

    fn key(self, failed: bool) -> &'static str {
        match (self, failed) {
            (Change::Archive(true), false) => "wm-archived",
            (Change::Archive(false), false) => "wm-back",
            (Change::Past(true), false) => "wm-past-shown",
            (Change::Past(false), false) => "wm-past-hidden",
            (Change::Archive(true), true) => "wm-archive-failed",
            (Change::Archive(false), true) => "wm-back-failed",
            (Change::Past(true), true) => "wm-past-not-shown",
            (Change::Past(false), true) => "wm-past-not-hidden",
        }
    }
}

/// What picking an option starts; Send and Delete belong to whoever shows the menu.
#[derive(Clone, Copy)]
pub struct OptionActions {
    /// A draft's id and name.
    pub on_send: Callback<(String, String)>,
    /// Its id, its name, the change.
    pub on_change: Callback<(String, String, Change)>,
    /// Its id and name, once the question was answered.
    pub on_delete: Callback<(String, String)>,
}

/// The ⋯ and its menu: a list under it on PC, a sheet on a phone. Nothing when there is
/// nothing to do.
#[component]
pub fn WorkshopOptions(
    of: Optioned,
    phone: bool,
    actions: OptionActions,
    /// The question before deleting; the page shows it once ([`DeleteQuestion`]).
    asking: RwSignal<Option<Optioned>>,
    /// The debug pages open it at once.
    #[prop(optional)]
    shown: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let lang = ui.lang.get_untracked();
    let list = of.does();
    if list.is_empty() {
        return ().into_any();
    }
    let open = RwSignal::new(shown);
    let ticked = RwSignal::new(if of.hidden_from_past {
        String::new()
    } else {
        "wm-in-past".to_string()
    });
    let options = list
        .iter()
        .map(|d| (d.key(&of).to_string(), t(lang, d.key(&of), None)))
        .collect::<Vec<_>>();
    let mut a = FluentArgs::new();
    a.set("name", of.name.clone());
    let label = t(lang, "pq-more", Some(&a));
    let title = of.name.clone();
    let pick = Callback::new(move |key: String| {
        let Some(does) = list.iter().copied().find(|d| d.key(&of) == key) else {
            return;
        };
        let (id, name) = (of.id.clone(), of.name.clone());
        match does {
            Does::Send => actions.on_send.run((id, name)),
            Does::Past => actions
                .on_change
                .run((id, name, Change::Past(of.hidden_from_past))),
            Does::Archive => actions.on_change.run((id, name, Change::Archive(true))),
            Does::BringBack => actions.on_change.run((id, name, Change::Archive(false))),
            Does::Delete if of.applied + of.pictures > 0 => asking.set(Some(of.clone())),
            Does::Delete => actions.on_delete.run((id, name)),
        }
    });
    view! {
        <span class="menu-anchor wo-more">
            <IconButton icon=Icon::More label=label on_click=Callback::new(move |_| open.update(|o| *o = !*o)) />
            <ChoiceMenu title=title value=ticked open=open phone=Signal::stored(phone)
                options=Signal::stored(options) on_pick=pick />
        </span>
    }
    .into_any()
}

/// "Delete Embedded Systems?", what goes and what stays (927:97518, phone 927:97750).
#[component]
pub fn DeleteQuestion(
    asking: RwSignal<Option<Optioned>>,
    on_delete: Callback<(String, String)>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let open = RwSignal::new(false);
    // The words stay while it closes.
    let of = RwSignal::new(Optioned::default());
    Effect::new(move |_| {
        if let Some(w) = asking.get() {
            of.set(w);
            open.set(true);
        } else {
            open.set(false);
        }
    });
    Effect::new(move |was: Option<bool>| {
        let now = open.get();
        if was == Some(true) && !now && asking.with_untracked(Option::is_some) {
            asking.set(None);
        }
        now
    });
    let title = Signal::derive(move || {
        let mut a = FluentArgs::new();
        a.set("name", of.with(|w| w.name.clone()));
        t(ui.lang.get(), "we-delete-title", Some(&a))
    });
    let body = Signal::derive(move || {
        let lang = ui.lang.get();
        of.with(|w| {
            [
                ("we-delete-applied", w.applied),
                ("we-delete-pictures", w.pictures),
            ]
            .into_iter()
            .filter(|(_, n)| *n > 0)
            .map(|(key, n)| {
                let mut a = FluentArgs::new();
                a.set("n", n);
                t(lang, key, Some(&a))
            })
            .collect::<Vec<_>>()
            .join(" ")
        })
    });
    view! {
        <Sheet open=open title=title body=body form=true confirm_dialog=true actions_start=true
            actions=Box::new(move || view! {
                <Button label=tr("ws-keep") kind=ButtonKind::Quiet on_click=Callback::new(move |_| open.set(false)) />
                <Button label=tr("pq-delete") kind=ButtonKind::Destructive on_click=Callback::new(move |_| {
                    let w = of.get_untracked();
                    open.set(false);
                    on_delete.run((w.id, w.name));
                }) />
            }.into_any()) />
    }
}

/// "Arduino first steps archived. Undo", or why it wasn't.
pub fn changed_note(
    lang: Lang,
    d: Changed,
    on_change: Callback<(String, String, Change)>,
) -> AnyView {
    let mut a = FluentArgs::new();
    a.set("name", d.name.clone());
    let key = d.change.key(d.failed.is_some());
    if let Some(code) = d.failed {
        a.set("code", code.as_str());
        return view! {
            <p class="form-message form-message-error t-label-regular" role="alert">
                <IconView icon=Icon::Alert size=18 />
                <span>{t(lang, key, Some(&a))}</span>
            </p>
        }
        .into_any();
    }
    view! {
        <p class="form-message form-message-success t-label-regular" role="status">
            <IconView icon=Icon::Check size=18 />
            <span>
                {t(lang, key, Some(&a))}" "
                <button type="button" class="message-action"
                    on:click=move |_| on_change.run((d.id.clone(), d.name.clone(), d.change.other()))>
                    {t(lang, "settings-undo", None)}
                </button>
            </span>
        </p>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_workshop_has_the_options_that_fit_it() {
        let draft = Optioned {
            can_send: true,
            can_edit: true,
            ..Default::default()
        };
        assert_eq!(draft.does(), [Does::Send, Does::Delete]);
        let ahead = Optioned {
            published: true,
            can_edit: true,
            ..Default::default()
        };
        assert_eq!(ahead.does(), [Does::Archive, Does::Delete]);
        let over = Optioned {
            done: true,
            ..ahead.clone()
        };
        assert_eq!(over.does(), [Does::Past, Does::Archive, Does::Delete]);
        let archived = Optioned {
            archived: true,
            ..over.clone()
        };
        assert_eq!(archived.does(), [Does::Past, Does::BringBack, Does::Delete]);
        // Someone who only works on it changes none of that.
        let reads = Optioned {
            can_edit: false,
            ..over
        };
        assert!(reads.does().is_empty());
    }
}
