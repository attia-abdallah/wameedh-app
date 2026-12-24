//! P5.11 from a tagged person (phone 175:101564, a dialog on PC): someone on a picture, with
//! "Doesn't want to appear in posts", who said so and when, and taking them off the picture.
//! It is the same field as in the list behind Media's ⋯ and on the person's page.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::ErrorCode;
use wameedh_supa::media::Tagged;

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, Sheet, Switch, TextField};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::no_posts::{NoPostsChange, NoPostsState, set_line};
use crate::screens::tagging::{Tag, TagAnswer, Tagging};

/// The field, for whoever may change it.
#[derive(Clone, Copy)]
pub struct Wishes {
    pub may: Signal<bool>,
    /// Everyone who has it on, with why, who set it and since when.
    pub list: RwSignal<NoPostsState>,
    pub load: Callback<()>,
    /// The picture it was changed from, the change, and who hears how it went.
    pub save: Callback<(String, NoPostsChange, TagAnswer)>,
}

#[component]
pub fn TaggedSheet(
    /// Who it is about; none closes it.
    person: RwSignal<Option<Tagged>>,
    /// The picture.
    #[prop(into)]
    item: Signal<Option<String>>,
    tagging: Tagging,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let wishes = tagging.wishes;
    let open = RwSignal::new(false);
    // Kept while the sheet closes, so its words don't go before it does.
    let shown = RwSignal::new(None::<Tagged>);
    let on = RwSignal::new(false);
    let reason = RwSignal::new(String::new());
    let saving = RwSignal::new(false);
    let taking = RwSignal::new(false);
    let failed = RwSignal::new(None::<(&'static str, String)>);
    Effect::new(move |_| {
        let p = person.get();
        if let Some(p) = &p {
            on.set(p.no_posts);
            reason.set(String::new());
            failed.set(None);
            shown.set(Some(p.clone()));
            if p.no_posts {
                wishes.load.run(());
            }
        }
        open.set(p.is_some());
    });
    Effect::new(move |was: Option<bool>| {
        let now = open.get();
        if was == Some(true) && !now {
            person.set(None);
        }
        now
    });
    let was_on = move || shown.with(|p| p.as_ref().is_some_and(|p| p.no_posts));
    let needs_reason = move || on.get() && !was_on();
    let blocked = Signal::derive(move || {
        taking.get() || (needs_reason() && reason.with(|r| r.trim().is_empty()))
    });
    let busy = move || saving.get_untracked() || taking.get_untracked();
    let answer = move |flag: RwSignal<bool>, key: &'static str| -> TagAnswer {
        Callback::new(move |got: Result<(), ErrorCode>| {
            if flag.try_set(false).is_some() {
                return;
            }
            match got {
                Ok(()) => open.set(false),
                Err(code) => failed.set(Some((key, code.as_str().into()))),
            }
        })
    };
    let save = Callback::new(move |_| {
        let (Some(p), Some(id)) = (shown.get_untracked(), item.get_untracked()) else {
            return;
        };
        if busy() || blocked.get_untracked() {
            return;
        }
        let now = on.get_untracked();
        if now == p.no_posts {
            open.set(false);
            return;
        }
        saving.set(true);
        failed.set(None);
        let why = reason.get_untracked().trim().to_string();
        wishes
            .save
            .run((id, (p.id, now, why), answer(saving, "np-failed")));
    });
    let take_off = Callback::new(move |_| {
        let (Some(p), Some(id)) = (shown.get_untracked(), item.get_untracked()) else {
            return;
        };
        if busy() {
            return;
        }
        taking.set(true);
        failed.set(None);
        tagging
            .save
            .run((id, Tag::Remove(p.id), answer(taking, "tg-failed")));
    });
    let line = move || {
        let id = shown.with(|p| p.as_ref().filter(|p| p.no_posts).map(|p| p.id.clone()))?;
        wishes.list.with(|s| match s {
            NoPostsState::Ready(all) => all
                .iter()
                .find(|n| n.id == id)
                .map(|n| set_line(ui.lang.get(), n))
                .filter(|l| !l.is_empty()),
            _ => None,
        })
    };
    view! {
        <Sheet open=open title=Signal::derive(move || shown.get().map(|p| p.name).unwrap_or_default())
            form=true wide=true
            actions=Box::new(move || view! {
                <Button label=tr("tg-off-this") kind=ButtonKind::Destructive busy=taking disabled=saving on_click=take_off />
                <Button label=tr("np-save") busy=saving disabled=blocked on_click=save />
            }.into_any())>
            {move || failed.get().map(|(key, code)| {
                let mut a = FluentArgs::new();
                a.set("code", code);
                view! {
                    <p class="form-message form-message-error t-label-regular" role="alert">
                        <IconView icon=Icon::Alert size=18 /><span>{t(ui.lang.get(), key, Some(&a))}</span>
                    </p>
                }
            })}
            <div class="np-switch">
                <div class="row">
                    <span class="row-text"><span class="row-title t-body">{tr("np-switch")}</span></span>
                    <Switch on=on label=tr("np-switch") />
                </div>
            </div>
            <Show when=needs_reason>
                <TextField label=tr("np-reason") value=reason autocomplete="off" />
            </Show>
            {move || line().map(|l| view! { <p class="t-caption np-set">{l}</p> })}
        </Sheet>
    }
}
