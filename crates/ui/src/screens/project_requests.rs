//! Applications to join (P6.08, 237:81764): each one waiting, with why, and what was answered.
//! "Not this time" can carry a word (237:81847).

use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::projects::Request;

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, IconButton, Sheet, SkeletonRow, StateBlock, TextArea};
use crate::i18n::{Sentences, t};
use crate::icons::Icon;
use crate::screens::contacts::{comma, not_loaded};
use crate::screens::ticket::failure;
use crate::screens::ticket_words::{args, day_said, first_name};
use crate::shared::load::Load;

pub type RequestsState = Load<Vec<Request>>;

#[derive(Clone, Copy)]
pub struct Answering {
    pub open: RwSignal<bool>,
    /// The one a word is written to.
    pub of: RwSignal<Option<Request>>,
    pub word: RwSignal<String>,
    /// The one on its way.
    pub busy: RwSignal<Option<String>>,
    /// The one that failed, and its code.
    pub failed: RwSignal<Option<(String, String)>>,
}

impl Answering {
    pub fn new() -> Self {
        Self {
            open: RwSignal::new(false),
            of: RwSignal::new(None),
            word: RwSignal::new(String::new()),
            busy: RwSignal::new(None),
            failed: RwSignal::new(None),
        }
    }

    pub fn clear(&self) {
        self.open.set(false);
        self.word.set(String::new());
        self.busy.set(None);
        self.failed.set(None);
    }
}

impl Default for Answering {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Copy)]
pub struct Acts {
    pub back: Callback<()>,
    pub retry: Callback<()>,
    pub person: Callback<(String, String)>,
    /// Its id, accepted or not, and a word.
    pub answer: Callback<(String, bool, String)>,
}

/// "Accepted by you, Tue 8 Dec. Sara is on the team", "Not this time, Tue 8 Dec".
fn answered(lang: Lang, r: &Request, today: Day) -> String {
    let day = day_said(lang, &r.on, today);
    let name = r
        .person
        .as_ref()
        .map(|p| p.name.clone())
        .unwrap_or_default();
    if r.status == "refused" {
        return [t(lang, "prj-not-this-time", None), day].join(comma(lang));
    }
    let by = match (&r.by, r.by_me) {
        (Some(by), false) => t(
            lang,
            "prj-accepted-by",
            Some(&args([("name", by.clone().into()), ("day", day.into())])),
        ),
        (_, true) => t(lang, "prj-accepted-me", Some(&args([("day", day.into())]))),
        _ => t(lang, "prj-accepted", Some(&args([("day", day.into())]))),
    };
    let on = t(
        lang,
        "prj-on-team",
        Some(&args([("name", first_name(&name).into())])),
    );
    [by, on].sentences()
}

#[component]
pub fn ProjectRequests(
    #[prop(into)] state: Signal<RequestsState>,
    answering: Answering,
    acts: Acts,
    today: Day,
    phone: bool,
    /// All in one project (237:81816): its name over the title.
    #[prop(into)]
    only: Signal<Option<String>>,
    #[prop(into)] offline: Signal<bool>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let row = move |r: Request| {
        let lang = ui.lang.get();
        let who = r.person.clone().unwrap_or_default();
        let what = [Some(r.project_name.clone()), r.part.clone()]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(comma(lang));
        let why = r.why.as_ref().map(|w| {
            t(
                lang,
                "prj-quote",
                Some(&args([("words", w.clone().into())])),
            )
        });
        let id = StoredValue::new(r.id.clone());
        let busy = Signal::derive(move || {
            answering
                .busy
                .with(|b| b.as_deref() == Some(id.read_value().as_str()))
        });
        let failed = move || {
            let (of, code) = answering.failed.get()?;
            if of != id.get_value() || answering.open.get() {
                return None;
            }
            // Somebody answered first, or the last place went.
            let key = match code.as_str() {
                "D-409" => "prj-answered-already",
                _ => "prj-not-saved",
            };
            failure(ui.lang.get(), key, Some(code))
        };
        let end = if r.status == "waiting" {
            let refuse = r.clone();
            let person = (who.id.clone(), who.name.clone());
            view! {
                {r.full.then(|| view! { <p class="t-label-regular pj-quiet">{t(lang, "prj-full", None)}</p> })}
                <div class="pj-answers">
                    <Button label=tr("prj-profile") kind=ButtonKind::Quiet on_click=Callback::new(move |()| acts.person.run(person.clone())) />
                    <Button label=tr("prj-not-this-time") kind=ButtonKind::Quiet disabled=Signal::derive(move || offline.get() || busy.get())
                        on_click=Callback::new(move |()| {
                            answering.word.set(String::new());
                            answering.failed.set(None);
                            answering.of.set(Some(refuse.clone()));
                            answering.open.set(true);
                        }) />
                    <Button label=tr("prj-accept") kind=ButtonKind::Secondary busy=busy disabled=Signal::derive(move || offline.get() || r.full)
                        on_click=Callback::new(move |()| acts.answer.run((id.get_value(), true, String::new()))) />
                </div>
                {failed}
            }
            .into_any()
        } else {
            view! { <p class="t-caption pj-quiet" role="status">{answered(lang, &r, today)}</p> }
                .into_any()
        };
        view! {
            <article class="pj-request">
                <h2 class="t-headline" dir="auto">{who.name}</h2>
                <p class="t-label-regular pj-quiet">{what}</p>
                {why.map(|w| view! { <p class="t-body pj-why" dir="auto">{w}</p> })}
                {end}
            </article>
        }
    };
    let list = move || {
        let lang = ui.lang.get();
        match state.get() {
            Load::Loading => view! {
                <div class="ib-loading" role="status" aria-label=tr("prj-requests-loading")>
                    {(0..4).map(|_| view! { <SkeletonRow /> }).collect_view()}
                </div>
            }
            .into_any(),
            Load::Error(code) => not_loaded(lang, "prj-requests-error", code, acts.retry),
            Load::Ready(all) if all.is_empty() => view! {
                <StateBlock icon=Icon::People title=tr("prj-no-requests") body="" />
            }
            .into_any(),
            Load::Ready(all) => {
                view! { <div class="pj-rows">{all.into_iter().map(row).collect_view()}</div> }
                    .into_any()
            }
        }
    };
    let name = move || {
        answering
            .of
            .with(|r| {
                r.as_ref()
                    .and_then(|r| r.person.as_ref().map(|p| p.name.clone()))
            })
            .unwrap_or_default()
    };
    let title = Signal::derive(move || {
        t(
            ui.lang.get(),
            "prj-not-for",
            Some(&args([("name", name().into())])),
        )
    });
    let label = Signal::derive(move || {
        let first = first_name(&name());
        t(
            ui.lang.get(),
            "prj-word-for",
            Some(&args([("name", first.into())])),
        )
    });
    let send = Callback::new(move |()| {
        if let Some(id) = answering
            .of
            .with_untracked(|r| r.as_ref().map(|r| r.id.clone()))
        {
            acts.answer.run((id, false, answering.word.get_untracked()));
        }
    });
    let sending =
        Signal::derive(move || answering.open.get() && answering.busy.with(Option::is_some));
    view! {
        {phone.then(|| view! {
            <div class="auth-nav give-nav ct-nav"><IconButton icon=Icon::Back label=tr("go-back") on_click=acts.back /></div>
        })}
        <div class="pj-page pj-list">
            {move || only.get().map(|n| view! { <p class="t-label-regular pj-quiet" dir="auto">{n}</p> })}
            <h1 class="t-large-title">{tr("prj-requests")}</h1>
            {list}
        </div>
        <Sheet open=answering.open title=title form=true actions=Box::new(move || view! {
            <Button label=tr("profile-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |()| answering.open.set(false)) />
            <Button label=tr("prj-send") busy=sending on_click=send />
        }.into_any())>
            <TextArea label=label value=answering.word />
            {move || answering.failed.get().and_then(|(_, code)| {
                let key = if code == "D-409" { "prj-answered-already" } else { "prj-not-sent" };
                failure(ui.lang.get(), key, Some(code))
            })}
        </Sheet>
    }
}
