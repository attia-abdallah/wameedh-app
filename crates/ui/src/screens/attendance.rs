//! P2.08 Attendance (79:1065, PC 142:53169): who came to each session, filled in by the
//! check-ins and changed by hand. Once a session is over, who wasn't marked is absent.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::door::{Door, DoorPerson, Mark};

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, ChoiceMenu, Sheet, SkeletonRow, StateBlock, TextField};
use crate::i18n::{Sentences, t};
use crate::icons::{Icon, IconView};
use crate::pdf;
use crate::screens::door::{Acts, Head, Look, Notes, clock, comma, day_words, number};
use crate::screens::media_export::save_table;
use crate::shared::load::Load;

/// What someone is in a session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Standing {
    Present,
    Absent,
    Justified,
    /// The session isn't over, and they haven't come yet.
    Awaited,
}

pub fn standing(mark: Option<&Mark>, over: bool) -> Standing {
    match mark.map(|m| m.status.as_str()) {
        Some("present") => Standing::Present,
        Some("justified") => Standing::Justified,
        Some(_) => Standing::Absent,
        None if over => Standing::Absent,
        None => Standing::Awaited,
    }
}

/// "Present, 13:56", "Absent", "Justified: exam rescheduled".
pub fn standing_line(lang: Lang, mark: Option<&Mark>, over: bool) -> String {
    let w = |k: &str| t(lang, k, None);
    let reason = mark.and_then(|m| m.reason.clone());
    let why = |key: &str| match &reason {
        Some(r) => {
            let mut a = FluentArgs::new();
            a.set("what", w(key));
            a.set("reason", r.clone());
            t(lang, "dr-because", Some(&a))
        }
        None => w(key),
    };
    match standing(mark, over) {
        Standing::Present => {
            let at = mark.and_then(|m| m.at.as_deref()).map(clock);
            let first = [Some(w("dr-present")), at]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(comma(lang));
            let more = mark.is_some_and(|m| m.let_in).then(|| w("dr-let-in"));
            [Some(first), more, reason]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .sentences()
        }
        Standing::Absent => why("dr-absent"),
        Standing::Justified => why("dr-justified"),
        Standing::Awaited => w("dr-awaited"),
    }
}

/// "Tue 8 Dec. 21 present, 2 absent, 1 justified"; what is none isn't said.
pub fn summary(lang: Lang, d: &Door, session: &str, over: bool) -> String {
    let count = |s: Standing| {
        d.people
            .iter()
            .filter(|p| standing(d.mark(session, &p.id), over) == s)
            .count()
    };
    let parts: Vec<String> = [
        ("dr-n-present", Standing::Present),
        ("dr-n-absent", Standing::Absent),
        ("dr-n-justified", Standing::Justified),
        ("dr-n-awaited", Standing::Awaited),
    ]
    .into_iter()
    .map(|(k, s)| (k, count(s)))
    .filter(|(_, n)| *n > 0)
    .map(|(k, n)| {
        let mut a = FluentArgs::new();
        a.set("n", n as u32);
        t(lang, k, Some(&a))
    })
    .collect();
    let day = d
        .sessions
        .iter()
        .find(|s| s.id == session)
        .and_then(|s| day_words(lang, s));
    [day, (!parts.is_empty()).then(|| parts.join(comma(lang)))]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .sentences()
}

/// The session's list, as a PDF or a CSV.
pub fn export(lang: Lang, d: &Door, session: &str, now: &(String, String), as_pdf: bool) {
    let over = d.is_over(session, &now.0, &now.1);
    let w = |k: &str| t(lang, k, None);
    let rows = d
        .people
        .iter()
        .map(|p| {
            let grp = p
                .grp
                .as_deref()
                .and_then(|g| d.groups.iter().find(|x| x.id == g))
                .map(|g| g.name.clone())
                .unwrap_or_default();
            [
                p.name.clone(),
                p.number.clone().unwrap_or_default(),
                grp,
                standing_line(lang, d.mark(session, &p.id), over),
            ]
            .map(|c| c.replace(['\u{2068}', '\u{2069}'], ""))
            .to_vec()
        })
        .collect();
    let mut a = FluentArgs::new();
    a.set("n", number(d, session).to_string());
    let line = [
        d.name.clone(),
        t(lang, "dr-session", Some(&a)),
        summary(lang, d, session, over),
    ]
    .to_vec()
    .sentences()
    .replace(['\u{2068}', '\u{2069}'], "");
    save_table(
        pdf::Table {
            title: w("dr-attendance"),
            line,
            heads: vec![
                (w("dr-col-name"), 180.0),
                (w("dr-number"), 80.0),
                (w("dr-col-group"), 70.0),
                (w("dr-attendance"), 240.0),
            ],
            rows,
            rtl: lang == Lang::Ar,
        },
        as_pdf,
    );
}

#[component]
pub fn Attendance(
    look: Look,
    acts: Acts,
    #[prop(into)] offline: Signal<bool>,
    phone: bool,
    /// Debug pages: a person's menu or the reason open.
    #[prop(optional)]
    start: &'static str,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let open = RwSignal::new(false);
    let choosing = RwSignal::new((start == "menu").then(|| "p1".to_string()));
    let exporting = RwSignal::new(false);
    let why = RwSignal::new(None::<DoorPerson>);
    let sheet = RwSignal::new(false);
    let reason = RwSignal::new(String::new());
    if start == "menu" {
        open.set(true);
    }
    if start == "reason" {
        why.set(look.state.with_untracked(|s| match s {
            Load::Ready(d) => d.people.first().cloned(),
            _ => None,
        }));
        sheet.set(true);
    }
    let session = move || look.session.get().unwrap_or_default();
    let over = move |d: &Door| {
        let (day, now) = look.now.get();
        d.is_over(&session(), &day, &now)
    };
    let views =
        move |d: &Door| {
            let lang = ui.lang.get();
            d.sessions
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let id = StoredValue::new(s.id.clone());
                let mut a = FluentArgs::new();
                a.set("n", (i + 1).to_string());
                let label = t(lang, "dr-session", Some(&a));
                let on = move || look.session.with(|s| id.with_value(|id| s.as_ref() == Some(id)));
                view! {
                    <button type="button" class="view t-label" aria-pressed=move || on().to_string()
                        on:click=move |_| look.session.set(Some(id.get_value()))>{label}</button>
                }
            })
            .collect_view()
        };
    let choices = Signal::derive(move || {
        let lang = ui.lang.get();
        let mut all: Vec<(String, String)> = [
            ("present", "dr-present"),
            ("absent", "dr-absent"),
            ("justified", "dr-justified-absence"),
        ]
        .map(|(v, k)| (v.to_string(), t(lang, k, None)))
        .to_vec();
        let marked = look.door().is_some_and(|d| {
            choosing.with(|c| c.as_ref().is_some_and(|c| d.mark(&session(), c).is_some()))
        });
        if marked {
            all.push(("clear".into(), t(lang, "dr-clear", None)));
        }
        all
    });
    let pick = Callback::new(move |v: String| {
        let Some(id) = choosing.get_untracked() else {
            return;
        };
        match v.as_str() {
            "justified" => {
                let d = look.state.get_untracked();
                let Load::Ready(d) = d else { return };
                reason.set(
                    d.mark(&look.session.get_untracked().unwrap_or_default(), &id)
                        .filter(|m| m.status == "justified")
                        .and_then(|m| m.reason.clone())
                        .unwrap_or_default(),
                );
                why.set(d.people.iter().find(|p| p.id == id).cloned());
                sheet.set(true);
            }
            "clear" => acts.on_mark.run((vec![id], None, None)),
            _ => acts.on_mark.run((vec![id], Some(v), None)),
        }
    });
    let justify = move || {
        let Some(p) = why.get_untracked() else { return };
        sheet.set(false);
        let r = reason.get_untracked().trim().to_string();
        acts.on_mark.run((
            vec![p.id],
            Some("justified".into()),
            (!r.is_empty()).then_some(r),
        ));
    };
    let row = move |d: &Door, p: &DoorPerson| {
        let lang = ui.lang.get();
        let s = session();
        let mark = d.mark(&s, &p.id);
        let line = standing_line(lang, mark, over(d));
        let id = StoredValue::new(p.id.clone());
        let value = mark.map(|m| m.status.clone()).unwrap_or_default();
        let text = view! {
            <span class="row-text">
                <span class="t-body-strong" dir="auto">{p.name.clone()}</span>
                <span class="ci-line t-label-regular">{line}</span>
            </span>
        };
        if !d.may_edit {
            return view! { <li class="row ci-row">{text}</li> }.into_any();
        }
        let mine =
            move || open.get() && choosing.with(|c| id.with_value(|id| c.as_ref() == Some(id)));
        let shown = Memo::new(move |_| mine());
        view! {
            <li class="menu-anchor at-row">
                <button type="button" class="row row-button" aria-haspopup="menu" aria-expanded=move || shown.get().to_string()
                    on:click=move |_| {
                        let again = shown.get_untracked();
                        choosing.set(Some(id.get_value()));
                        open.set(!again);
                    }>
                    {text}
                    <IconView icon=Icon::ChevronDown size=20 />
                </button>
                <Show when=move || shown.get()>
                    <ChoiceMenu title=tr("dr-attendance") value=RwSignal::new(value.clone()) open=open
                        phone=Signal::stored(phone) options=choices on_pick=pick />
                </Show>
            </li>
        }
        .into_any()
    };
    let page = move |d: Door| {
        let lang = ui.lang.get();
        let s = session();
        let (today, _) = look.now.get();
        let at = d.sessions.iter().find(|x| x.id == s).cloned();
        let marked = d.attendance.iter().any(|m| m.session == s);
        let ahead = at
            .as_ref()
            .and_then(|x| x.day.clone())
            .is_some_and(|day| day > today);
        if d.sessions.is_empty() {
            return view! { <StateBlock icon=Icon::Calendar title=tr("dr-no-session") body=tr("dr-no-session-body") /> }.into_any();
        }
        if ahead && !marked {
            let mut a = FluentArgs::new();
            a.set("n", number(&d, &s).to_string());
            a.set(
                "day",
                at.as_ref()
                    .and_then(|x| day_words(lang, x))
                    .unwrap_or_default(),
            );
            let from = at.as_ref().and_then(|x| x.starts.clone());
            let key = if from.is_some() {
                "dr-starts-at"
            } else {
                "dr-starts"
            };
            a.set("time", from.unwrap_or_default());
            return view! {
                <p class="mw-line t-body">{at.as_ref().and_then(|x| day_words(lang, x))}</p>
                <Notes look=look acts=acts offline=offline />
                <StateBlock icon=Icon::Workshop title=t(lang, key, Some(&a)) body=t(lang, "dr-starts-body", None) />
            }
            .into_any();
        }
        if d.people.is_empty() {
            return view! { <StateBlock icon=Icon::People title=tr("dr-nobody") body=tr("dr-nobody-body") /> }.into_any();
        }
        view! {
            <p class="mw-line t-body">{summary(lang, &d, &s, over(&d))}</p>
            <Notes look=look acts=acts offline=offline />
            <ul class="list-card ci-list">{d.people.iter().map(|p| row(&d, p)).collect_view()}</ul>
        }
        .into_any()
    };
    let exports = Signal::derive(move || {
        [("pdf", "ct-export-pdf"), ("csv", "ct-export-csv")]
            .map(|(v, k)| (v.to_string(), t(ui.lang.get(), k, None)))
            .to_vec()
    });
    let on_export = Callback::new(move |v: String| {
        if let Load::Ready(d) = look.state.get_untracked() {
            let s = look.session.get_untracked().unwrap_or_default();
            export(
                ui.lang.get_untracked(),
                &d,
                &s,
                &look.now.get_untracked(),
                v == "pdf",
            );
        }
    });
    let there = Memo::new(move |_| {
        look.state
            .with(|s| matches!(s, Load::Ready(d) if !d.people.is_empty() && !d.sessions.is_empty()))
    });
    // Nothing to export from a session that hasn't started.
    let before = Signal::derive(move || {
        let s = session();
        let (today, _) = look.now.get();
        look.door().is_some_and(|d| {
            !d.attendance.iter().any(|m| m.session == s)
                && d.sessions
                    .iter()
                    .any(|x| x.id == s && x.day.as_ref().is_some_and(|day| *day > today))
        })
    });
    view! {
        <div class="wm mw at" class:wm-phone=phone>
            <Head title=tr("dr-attendance") on_back=acts.on_back phone=phone />
            {move || look.door().filter(|d| !d.sessions.is_empty()).map(|d| view! {
                <p class="mw-line t-body" dir="auto">{d.name.clone()}</p>
                <div class="views at-views" role="group" aria-label=tr("dr-sessions")>{views(&d)}</div>
            })}
            {move || (!there.get()).then(|| view! { <Notes look=look acts=acts offline=offline /> })}
            {move || match look.state.get() {
                Load::Loading => view! { <div class="wm-loading">{(0..6).map(|_| view! { <SkeletonRow /> }).collect_view()}</div> }.into_any(),
                Load::Error(code) => crate::screens::contacts::not_loaded(ui.lang.get(), "dr-attendance-error", code, acts.on_retry),
                Load::Ready(d) => page(d),
            }}
            <Show when=move || there.get()>
                <div class="at-foot menu-anchor">
                    <Button label=tr("dr-export") kind=ButtonKind::Secondary disabled=before on_click=Callback::new(move |_| exporting.update(|e| *e = !*e)) />
                    <ChoiceMenu title=tr("dr-export") value=RwSignal::new(String::new()) open=exporting
                        phone=Signal::stored(phone) options=exports on_pick=on_export />
                </div>
            </Show>
            <Sheet open=sheet title=tr("dr-justified-absence") body=Signal::derive(move || why.get().map(|p| p.name).unwrap_or_default())
                form=true
                actions=Box::new(move || view! {
                    <Button label=tr("profile-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |()| sheet.set(false)) />
                    <Button label=tr("profile-save") on_click=Callback::new(move |()| justify()) />
                }.into_any())>
                <form on:submit=move |ev| { ev.prevent_default(); justify(); }>
                    <TextField label=tr("dr-reason") value=reason autocomplete="off" />
                </form>
            </Sheet>
        </div>
    }
}

/// `#attendance-*`.
#[cfg(debug_assertions)]
#[component]
pub fn AttendancePreview(state: String) -> impl IntoView {
    use crate::screens::door::{Waiting, What, sample};
    let ui = expect_context::<Ui>();
    let look = Look::new();
    let mut door = sample::door(ui.lang.get_untracked());
    door.may_edit = state != "readonly";
    let session = if state == "before" { "s2" } else { "s1" };
    look.session.set(Some(session.into()));
    look.now.set((
        "2026-12-08".into(),
        if state == "during" { "14:10" } else { "17:00" }.into(),
    ));
    match state.as_str() {
        "during" => door.attendance.truncate(9),
        "nobody" => door.people.clear(),
        "nosession" => door.sessions.clear(),
        "sync" => look.waiting.set(vec![
            Waiting {
                workshop: "embedded".into(),
                session: "s1".into(),
                what: What::Mark {
                    people: Vec::new(),
                    status: None,
                    reason: None
                },
            };
            3
        ]),
        _ => {}
    }
    look.state.set(match state.as_str() {
        "loading" => Load::Loading,
        "error" => Load::Error("D-503".into()),
        _ => Load::Ready(door),
    });
    let offline = Signal::stored(state == "sync");
    let start = match state.as_str() {
        "menu" => "menu",
        "reason" => "reason",
        _ => "",
    };
    sample::framed("workshop-management", move |phone| {
        view! { <Attendance look=look acts=sample::acts() offline=offline phone=phone start=start /> }.into_any()
    })
}

#[cfg(all(test, debug_assertions))]
mod tests {
    use super::*;
    use crate::screens::door::sample;

    fn plain(s: String) -> String {
        s.replace(['\u{2068}', '\u{2069}'], "")
    }

    #[test]
    fn the_lines_say_what_figma_says() {
        let d = sample::door(Lang::En);
        let line = |i: usize| plain(standing_line(Lang::En, d.mark("s1", &d.people[i].id), true));
        assert_eq!(line(0), "Present, 13:56");
        assert_eq!(line(1), "Absent");
        assert_eq!(line(2), "Justified: exam rescheduled");
        assert_eq!(
            plain(summary(Lang::En, &d, "s1", true)),
            "Tue 8 Dec. 21 present, 2 absent, 1 justified"
        );
    }

    #[test]
    fn nobody_is_absent_before_the_end() {
        assert_eq!(standing(None, false), Standing::Awaited);
        assert_eq!(standing(None, true), Standing::Absent);
        let d = sample::door(Lang::En);
        assert_eq!(
            plain(summary(Lang::En, &d, "s2", false)),
            "Tue 15 Dec. 24 not in yet"
        );
    }
}
