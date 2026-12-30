//! P2.12 Who's coming (80:985, PC 142:53653): the answers to the next session's reminder, a
//! seat freed (142:51446), the waiting list the organiser picks from, and nobody's answer yet
//! (142:51386).

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::applications::Standing;
use wameedh_supa::coming::{Answers, Asked, CantCome, WaitsFor};
use wameedh_supa::results::{FirstSession, Message, Results};

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, ListCard, Sheet, SkeletonRow, StateBlock};
use crate::i18n::{Sentences, t};
use crate::icons::{Icon, IconView};
use crate::screens::application_status::ordinal;
use crate::screens::contacts::{not_loaded, offline_line};
use crate::screens::door::Head;
use crate::screens::results::group_message;
use crate::shared::load::Load;

pub type ComingState = Load<Answers>;

/// The last thing done here, said over the lists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Note {
    /// A seat was freed; whether somebody is on the waiting list.
    Freed(bool),
    /// Who is in, how many are accepted now and for how many seats.
    LetIn(String, u32, Option<u32>),
    NotFreed(String, String),
    NotLetIn(String, String),
}

fn with(pairs: &[(&'static str, String)]) -> FluentArgs<'static> {
    let mut a = FluentArgs::new();
    for (k, v) in pairs {
        a.set(*k, v.clone());
    }
    a
}

/// "today", "tomorrow", "Tue 8 Dec".
fn day_said(lang: Lang, day: &str, today: &str) -> String {
    match (Day::parse(day), Day::parse(today)) {
        (Some(d), Some(n)) if d == n => t(lang, "wpg-in-today", None),
        (Some(d), Some(n)) if d == n.add_days(1) => t(lang, "wpg-in-tomorrow", None),
        (Some(d), _) => d.short_with_weekday(lang),
        _ => day.to_string(),
    }
}

/// Nobody has answered.
fn silent(a: &Answers) -> bool {
    a.coming == 0 && a.cant.is_empty()
}

/// "Session 1, tomorrow. 19 coming, 2 can't, 3 didn't answer", or when they are asked.
pub fn line(lang: Lang, a: &Answers, s: &Asked) -> String {
    if silent(a) && !s.reminded {
        return match s.reminds_at.as_deref().and_then(|at| at.split_once('T')) {
            Some((day, time)) => t(
                lang,
                if day == a.today {
                    "wc-goes-today"
                } else {
                    "wc-goes"
                },
                Some(&with(&[
                    ("day", day_said(lang, day, &a.today)),
                    ("time", time.to_string()),
                ])),
            ),
            None => t(lang, "wc-no-reminder", None),
        };
    }
    let comma = if lang == Lang::Ar { "، " } else { ", " };
    let session = t(lang, "dr-session", Some(&with(&[("n", s.n.to_string())])));
    let counts = [
        ("wc-n-coming", a.coming as usize),
        ("wc-n-cant", a.cant.len()),
        ("wc-n-silent", a.silent as usize),
    ]
    .into_iter()
    .filter(|(_, n)| *n > 0)
    .map(|(key, n)| {
        let mut x = FluentArgs::new();
        x.set("n", n);
        t(lang, key, Some(&x))
    })
    .collect::<Vec<_>>()
    .join(comma);
    let head = format!("{session}{comma}{}", day_said(lang, &s.day, &a.today));
    if counts.is_empty() {
        head
    } else {
        [head, counts].sentences()
    }
}

/// What someone let in reads: the accepted people's message, with the next session when the
/// first is over.
pub fn message_in(lang: Lang, mut all: Results, next: Option<&Asked>, today: &str) -> Message {
    if let Some(next) = next
        && all.first.as_ref().is_some_and(|f| f.day.as_str() < today)
    {
        all.first = Some(FirstSession {
            day: next.day.clone(),
            starts: next.starts.clone(),
            room: None,
        });
    }
    group_message(lang, &all, Standing::Accepted)
}

/// "1 seat is free", when there are fewer accepted than seats.
fn free_seats(lang: Lang, a: &Answers) -> Option<String> {
    let n = a.seats?.checked_sub(a.accepted).filter(|n| *n > 0)?;
    let mut x = FluentArgs::new();
    x.set("n", n);
    Some(t(lang, "wc-seats-free", Some(&x)))
}

fn note_view(lang: Lang, n: &Note) -> AnyView {
    let (bad, words) = match n {
        Note::Freed(waits) => (
            false,
            t(
                lang,
                if *waits {
                    "wc-freed"
                } else {
                    "wc-freed-nobody"
                },
                None,
            ),
        ),
        Note::LetIn(who, accepted, seats) => (
            false,
            match seats {
                Some(s) if accepted > s => {
                    let mut a = FluentArgs::new();
                    a.set("name", who.clone());
                    a.set("accepted", *accepted);
                    a.set("seats", *s);
                    t(lang, "wc-in-over", Some(&a))
                }
                _ => t(lang, "wc-in", Some(&with(&[("name", who.clone())]))),
            },
        ),
        Note::NotFreed(who, code) => (
            true,
            t(
                lang,
                "wc-not-freed",
                Some(&with(&[("name", who.clone()), ("code", code.clone())])),
            ),
        ),
        Note::NotLetIn(who, code) => (
            true,
            t(
                lang,
                "wc-not-in",
                Some(&with(&[("name", who.clone()), ("code", code.clone())])),
            ),
        ),
    };
    if bad {
        view! {
            <p class="form-message form-message-error t-label-regular" role="alert">
                <IconView icon=Icon::Alert size=18 /><span>{words}</span>
            </p>
        }
        .into_any()
    } else {
        view! {
            <p class="form-message form-message-success t-label-regular" role="status">
                <IconView icon=Icon::Check size=18 /><span>{words}</span>
            </p>
        }
        .into_any()
    }
}

#[component]
pub fn ComingPage(
    #[prop(into)] state: Signal<ComingState>,
    /// Out of the list, and freed when their time to undo is over.
    #[prop(into)]
    freeing: Signal<Vec<CantCome>>,
    #[prop(into)] note: Signal<Option<Note>>,
    /// Let in when their time to undo is over.
    #[prop(into)]
    letting: Signal<Vec<WaitsFor>>,
    /// Whose seat is about to be freed: the question is open.
    asked: RwSignal<Option<CantCome>>,
    on_free: Callback<CantCome>,
    on_undo: Callback<String>,
    on_let_in: Callback<WaitsFor>,
    on_stay_out: Callback<String>,
    #[prop(into)] offline: Signal<bool>,
    #[prop(into)] loaded_at: Signal<Option<String>>,
    on_retry: Callback<()>,
    on_back: Callback<()>,
    phone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |key: &'static str| Signal::derive(move || t(ui.lang.get(), key, None));
    let shown = Memo::new(move |_| match state.get() {
        Load::Ready(mut a) => {
            freeing.with(|f| {
                a.cant
                    .retain(|c| !f.iter().any(|x| x.application == c.application));
            });
            letting.with(|l| {
                a.waiting
                    .retain(|w| !l.iter().any(|x| x.application == w.application));
            });
            Some(a)
        }
        _ => None,
    });
    let undo = move |key: &'static str, name: String, back: Callback<String>, id: String| {
        let lang = ui.lang.get();
        view! {
            <p class="form-message form-message-success t-label-regular" role="status">
                <IconView icon=Icon::Check size=18 />
                <span>
                    {t(lang, key, Some(&with(&[("name", name)])))} " "
                    <button type="button" class="link-button t-label" on:click=move |_| back.run(id.clone())>
                        {t(lang, "settings-undo", None)}
                    </button>
                </span>
            </p>
        }
    };
    let said = move || {
        let freed = freeing.with(|f| f.last().cloned());
        let comes = letting.with(|l| l.last().cloned());
        if freed.is_none() && comes.is_none() {
            return note.get().map(|n| note_view(ui.lang.get(), &n));
        }
        Some(
            view! {
                {freed.map(|c| undo("wc-freeing", c.name, on_undo, c.application))}
                {comes.map(|w| undo("wc-letting", w.name, on_stay_out, w.application))}
            }
            .into_any(),
        )
    };
    let person = |name: String, caption: Option<String>, end: Option<AnyView>| {
        view! {
            <div class="row">
                <span class="row-text">
                    <span class="row-title t-body" dir="auto">{name}</span>
                    {caption.map(|c| view! { <span class="row-caption t-label-regular" dir="auto">{c}</span> })}
                </span>
                {end}
            </div>
        }
    };
    let body = move || {
        let lang = ui.lang.get();
        let a = match state.with(|s| match s {
            Load::Loading => Err(None),
            Load::Error(code) => Err(Some(code.clone())),
            Load::Ready(_) => Ok(()),
        }) {
            Err(None) => {
                return view! {
                    <div class="wm-loading">{(0..4).map(|_| view! { <SkeletonRow /> }).collect_view()}</div>
                }
                .into_any();
            }
            Err(Some(code)) => return not_loaded(lang, "wc-error", code, on_retry),
            Ok(()) => shown.get().unwrap_or_default(),
        };
        let may = a.may_edit;
        let nobody = a.session.is_some() && silent(&a);
        // The words of Figma's empty state are true of the reminder a day before only.
        let day_before = a.session.as_ref().is_some_and(|s| {
            s.reminds_at
                .as_deref()
                .is_some_and(|at| !at.starts_with(&s.day))
        });
        let waiting_for_answers = nobody.then(|| {
            view! {
                <StateBlock icon=Icon::People title=tr("wc-none")
                    body=tr(if day_before { "wc-none-body" } else { "wc-none-any" }) />
            }
        });
        let cant = (!a.cant.is_empty()).then(|| {
            let rows = a
                .cant
                .iter()
                .cloned()
                .map(|c| {
                    let who = c.clone();
                    let end = may.then(|| {
                        view! {
                            <Button label=tr("wc-free") kind=ButtonKind::Secondary disabled=offline
                                on_click=Callback::new(move |()| asked.set(Some(who.clone()))) />
                        }
                        .into_any()
                    });
                    person(c.name, c.note, end)
                })
                .collect_view();
            view! {
                <section class="wms-sent">
                    <h2 class="t-headline">{t(lang, "wc-cant", None)}</h2>
                    <ListCard>{rows}</ListCard>
                </section>
            }
        });
        let waiting = (!a.waiting.is_empty()).then(|| {
            let rows = a
                .waiting
                .iter()
                .cloned()
                .map(|w| {
                    let end = may.then(|| {
                        let who = w.clone();
                        view! {
                        <Button label=tr("wc-let-in") kind=ButtonKind::Secondary disabled=offline
                            on_click=Callback::new(move |()| on_let_in.run(who.clone())) />
                    }
                    .into_any()
                    });
                    person(w.name, Some(ordinal(lang, w.place)), end)
                })
                .collect_view();
            view! {
                <section class="wms-sent">
                    <h2 class="t-headline">{t(lang, "wc-waiting", None)}</h2>
                    {free_seats(lang, &a).map(|s| view! { <p class="t-body mw-line">{s}</p> })}
                    <ListCard>{rows}</ListCard>
                </section>
            }
        });
        let first = match &a.session {
            Some(s) => line(lang, &a, s),
            None => t(lang, "rm-over", None),
        };
        view! {
            <p class="mw-line t-body">{first}</p>
            {said}
            {waiting_for_answers}
            {cant}
            {waiting}
        }
        .into_any()
    };
    let open = RwSignal::new(false);
    // Each follows the other, and only when it differs: a set always tells the other one.
    Effect::new(move |_| {
        let is = asked.with(Option::is_some);
        if open.get_untracked() != is {
            open.set(is);
        }
    });
    Effect::new(move |_| {
        if !open.get() && asked.with_untracked(Option::is_some) {
            asked.set(None);
        }
    });
    let question = Signal::derive(move || {
        let name = asked
            .with(|a| a.as_ref().map(|c| c.name.clone()))
            .unwrap_or_default();
        t(
            ui.lang.get(),
            "wc-free-title",
            Some(&with(&[("name", name)])),
        )
    });
    let means = Signal::derive(move || {
        let lang = ui.lang.get();
        let (n, waits) = shown.with(|a| {
            a.as_ref()
                .map_or((1, false), |a| (a.sessions, !a.waiting.is_empty()))
        });
        let mut x = FluentArgs::new();
        x.set("n", n);
        let next = t(
            lang,
            if waits {
                "wc-free-next"
            } else {
                "wc-free-nobody"
            },
            None,
        );
        format!("{} {next}", t(lang, "wc-free-body", Some(&x)))
    });
    view! {
        <div class="wm mw" class:wm-phone=phone>
            <Head title=tr("wc-title") on_back=on_back phone=phone />
            {move || (offline.get() && state.with(|s| matches!(s, Load::Ready(_))))
                .then(|| offline_line(ui.lang.get(), loaded_at.get()))}
            {body}
        </div>
        <Sheet open=open title=question body=means form=true confirm_dialog=true actions_start=true
            actions=Box::new(move || view! {
                <Button label=tr("profile-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |()| open.set(false)) />
                <Button label=tr("wc-free") kind=ButtonKind::Destructive on_click=Callback::new(move |()| {
                    if let Some(c) = asked.get_untracked() {
                        on_free.run(c);
                    }
                    open.set(false);
                }) />
            }.into_any())>
            ""
        </Sheet>
    }
}

/// Figma's Embedded Systems, session 1.
#[cfg(any(test, debug_assertions))]
fn sample() -> Answers {
    let waits = |application: &str, name: &str, place| WaitsFor {
        application: application.into(),
        name: name.into(),
        place,
    };
    Answers {
        id: "w".into(),
        name: "Embedded Systems".into(),
        today: "2026-12-07".into(),
        seats: Some(24),
        may_edit: true,
        sessions: 4,
        accepted: 24,
        session: Some(Asked {
            id: "s1".into(),
            n: 1,
            day: "2026-12-08".into(),
            starts: Some("14:00".into()),
            reminded: true,
            reminds_at: Some("2026-12-08T13:00".into()),
        }),
        coming: 19,
        silent: 3,
        cant: vec![
            CantCome {
                application: "a1".into(),
                name: "Mahdi Haddad".into(),
                note: Some("Exam rescheduled to Tuesday".into()),
            },
            CantCome {
                application: "a2".into(),
                name: "Rania Saidi".into(),
                note: None,
            },
        ],
        waiting: vec![
            waits("b1", "Sara Meziane", 1),
            waits("b2", "Imane Cherif", 2),
        ],
    }
}

/// `#coming-*`.
#[cfg(debug_assertions)]
#[component]
pub fn ComingPreview(state: String) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let ar = ui.lang.get_untracked() == Lang::Ar;
    let mut a = sample();
    if ar {
        a.cant[0].name = "مهدي حداد".into();
        a.cant[0].note = Some("تأجل الامتحان إلى الثلاثاء".into());
        a.cant[1].name = "رانيا سعيدي".into();
        a.waiting[0].name = "سارة مزيان".into();
        a.waiting[1].name = "إيمان شريف".into();
    }
    let k = state.as_str();
    let mut freeing = Vec::new();
    match k {
        "nobody" => {
            a.coming = 0;
            a.silent = 24;
            a.cant.clear();
            a.waiting.clear();
            if let Some(s) = &mut a.session {
                s.reminded = false;
                s.reminds_at = Some("2026-12-07T14:00".into());
            }
        }
        "freeing" => freeing.push(a.cant[0].clone()),
        "freed" | "freednobody" => {
            a.cant.remove(0);
            a.accepted = 23;
            if k == "freednobody" {
                a.waiting.clear();
            }
        }
        // Somebody withdrew by themselves.
        "free" => a.accepted = 22,
        "readonly" => a.may_edit = false,
        "over" => {
            a.session = None;
            a.cant.clear();
        }
        _ => {}
    }
    let first = a.waiting.first().map(|w| w.name.clone());
    let note = match k {
        "freed" | "freednobody" => Some(Note::Freed(k == "freed")),
        "in" => first.map(|n| Note::LetIn(n, 24, Some(24))),
        "inover" => first.map(|n| Note::LetIn(n, 25, Some(24))),
        "notfreed" => Some(Note::NotFreed(a.cant[0].name.clone(), "D-503".into())),
        "notin" => first.map(|n| Note::NotLetIn(n, "D-503".into())),
        _ => None,
    };
    let asked = RwSignal::new((k == "ask").then(|| a.cant[0].clone()));
    let letting: Vec<WaitsFor> = (k == "letting")
        .then(|| a.waiting[1].clone())
        .into_iter()
        .collect();
    let offline = k == "offline";
    let now = Signal::stored(match k {
        "loading" => Load::Loading,
        "error" => Load::Error("D-503".into()),
        _ => Load::Ready(a),
    });
    crate::screens::door::sample::framed("workshop-management", move |phone| {
        view! {
            <ComingPage state=now freeing=Signal::stored(freeing.clone()) note=Signal::stored(note.clone())
                letting=Signal::stored(letting.clone()) asked=asked
                on_free=Callback::new(|_| ()) on_undo=Callback::new(|_| ()) on_let_in=Callback::new(|_| ()) on_stay_out=Callback::new(|_| ())
                offline=Signal::stored(offline) loaded_at=Signal::stored(Some("09:40".to_string()))
                on_retry=Callback::new(|()| ()) on_back=Callback::new(|()| ()) phone=phone />
        }
        .into_any()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain(s: String) -> String {
        s.replace(['\u{2068}', '\u{2069}'], "")
    }

    #[test]
    fn says_who_comes() {
        let mut a = sample();
        let s = a.session.clone().unwrap();
        assert_eq!(
            plain(line(Lang::En, &a, &s)),
            "Session 1, tomorrow. 19 coming, 2 can’t, 3 didn’t answer"
        );
        a.coming = 0;
        a.cant.clear();
        let asked = Asked {
            reminded: false,
            reminds_at: Some("2026-12-07T14:00".into()),
            ..s
        };
        assert_eq!(
            plain(line(Lang::En, &a, &asked)),
            "Reminders go out at 14:00 today"
        );
    }

    #[test]
    fn says_the_seats_left() {
        let mut a = sample();
        assert_eq!(free_seats(Lang::En, &a), None);
        a.accepted = 23;
        assert_eq!(
            free_seats(Lang::En, &a).map(plain),
            Some("1 seat is free".into())
        );
        a.accepted = 25;
        assert_eq!(free_seats(Lang::En, &a), None);
        a.seats = None;
        assert_eq!(free_seats(Lang::En, &a), None);
    }

    #[test]
    fn someone_let_in_late_reads_the_next_session() {
        let next = sample().session;
        let all = |day: &str| Results {
            name: "Embedded Systems".into(),
            first: Some(FirstSession {
                day: day.into(),
                starts: Some("10:00".into()),
                room: None,
            }),
            ..Results::default()
        };
        let reads = |day| message_in(Lang::En, all(day), next.as_ref(), "2026-12-07").body;
        assert!(reads("2026-12-01").contains("Tue 8 Dec, 14:00"));
        assert!(reads("2026-12-07").contains("Mon 7 Dec, 10:00"));
    }
}
