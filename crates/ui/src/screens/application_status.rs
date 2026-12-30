//! P1.05 Application status (phone 56:2500, PC 453:33172 in the pane beside the list): the
//! application down the copper trace. Sent, accepted (56:2539), waiting list (56:2578),
//! not this time (56:2617), withdraw (138:104682) and withdrawn (138:104721), loading,
//! offline (138:104819: the last status seen, Withdraw waits), and a seat an organiser freed
//! (1163:101565).

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::tickets::OwnPlace;
use wameedh_supa::workshops::MyApplication;

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, IconButton, Sheet, SkeletonRow};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::contacts::comma;
use crate::screens::groups::named;
use crate::screens::workshop_page::instructors_line;
use crate::shared::load::{Load, load_error};

pub type StatusState = Load<MyApplication>;

#[derive(Clone, Copy)]
pub struct StatusForm {
    pub open: RwSignal<bool>,
    pub state: RwSignal<StatusState>,
    /// "09:40": when it was loaded, for the offline banner.
    pub at: RwSignal<String>,
    pub confirm: RwSignal<bool>,
    pub busy: RwSignal<bool>,
    pub failed: RwSignal<Option<String>>,
}

impl StatusForm {
    pub fn new() -> Self {
        Self {
            open: RwSignal::new(false),
            state: RwSignal::new(StatusState::Loading),
            at: RwSignal::new(String::new()),
            confirm: RwSignal::new(false),
            busy: RwSignal::new(false),
            failed: RwSignal::new(None),
        }
    }
}

/// How a step of the trace reads: done, where it stands now, or still to come.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    Done,
    Now,
    Next,
}

/// "Fri 4 Dec, 21:14".
pub fn moment(lang: Lang, at: &str) -> String {
    let (day, time) = at.split_once('T').unwrap_or((at, ""));
    let sep = if lang == Lang::Ar { "، " } else { ", " };
    let day = Day::parse(day).map(|d| d.short_with_weekday(lang));
    [day, (!time.is_empty()).then(|| time.to_string())]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(sep)
}

/// "2nd", "2e", "2".
pub(crate) fn ordinal(lang: Lang, n: u32) -> String {
    match lang {
        Lang::En => {
            let end = match (n % 10, n % 100) {
                (_, 11..=13) => "th",
                (1, _) => "st",
                (2, _) => "nd",
                (3, _) => "rd",
                _ => "th",
            };
            format!("{n}{end}")
        }
        Lang::Fr => format!("{n}{}", if n == 1 { "re" } else { "e" }),
        Lang::Ar => n.to_string(),
    }
}

/// Accepted: "Group A, A103" and who teaches it, "Team 3" and its mentor (vision 7.3).
fn own_place(lang: Lang, place: &OwnPlace) -> Option<AnyView> {
    let group = place.group.as_ref().map(|g| {
        let title = [Some(named(lang, "gr-group", &g.name)), g.room.clone()]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(comma(lang));
        (title, instructors_line(lang, &g.instructors))
    });
    let team = place.team.as_ref().map(|team| {
        let title = team
            .name
            .clone()
            .unwrap_or_else(|| named(lang, "gr-team", &team.n.to_string()));
        let mentor = team.mentor.as_deref();
        (title, mentor.map(|m| named(lang, "gr-mentor-is", m)))
    });
    let list: Vec<_> = [group, team]
        .into_iter()
        .flatten()
        .map(|(title, line)| {
            view! {
                <li>
                    <span class="t-body wpg-step-title">{title}</span>
                    {line.map(|l| view! { <span class="t-label-regular">{l}</span> })}
                </li>
            }
        })
        .collect();
    (!list.is_empty()).then(|| view! { <ul class="st-place">{list}</ul> }.into_any())
}

/// "24 seats for 61 applications.": only when there were more people than seats.
fn seats_line(lang: Lang, a: &MyApplication) -> Option<String> {
    let (seats, n) = (a.seats?, a.applications?);
    (n > seats).then(|| {
        let mut x = FluentArgs::new();
        x.set("seats", seats);
        x.set("n", n);
        t(lang, "st-declined-body", Some(&x))
    })
}

fn steps(lang: Lang, a: &MyApplication) -> Vec<(String, Option<String>, Step)> {
    let w = |k: &str| t(lang, k, None);
    let applied = |s: Step| (w("st-applied"), Some(moment(lang, &a.sent_at)), s);
    let reviewed = a
        .answered_at
        .as_deref()
        .map(|at| (w("st-reviewed"), Some(moment(lang, at)), Step::Done));
    match a.status.as_str() {
        "withdrawn" => vec![
            applied(Step::Done),
            (
                w("st-withdrawn"),
                a.withdrawn_at.as_deref().map(|at| moment(lang, at)),
                Step::Now,
            ),
        ],
        "waiting" => {
            let title = match a.place {
                Some(n) => {
                    let mut x = FluentArgs::new();
                    x.set("place", ordinal(lang, n));
                    t(lang, "st-waiting-place", Some(&x))
                }
                None => w("st-waiting"),
            };
            [Some(applied(Step::Done)), reviewed]
                .into_iter()
                .flatten()
                .chain([(title, Some(w("ap-waiting-body")), Step::Now)])
                .collect()
        }
        "accepted" | "declined" => {
            let (title, body) = if a.status == "accepted" {
                (w("st-accepted"), Some(w("st-accepted-body")))
            } else if a.freed {
                (w("st-freed"), Some(w("st-freed-body")))
            } else {
                (w("st-declined"), seats_line(lang, a))
            };
            [Some(applied(Step::Done)), reviewed]
                .into_iter()
                .flatten()
                .chain([(title, body, Step::Now)])
                .collect()
        }
        // Waiting for the review, or reviewed and the answer not sent yet: the light moves
        // on only when it is really done (abdallah, 24 Dec).
        _ => {
            let (first, review) = match a.reviewed_on.as_deref() {
                Some(day) => (
                    Step::Done,
                    (w("st-reviewed"), Some(moment(lang, day)), Step::Now),
                ),
                None => (Step::Now, (w("st-to-review"), None, Step::Next)),
            };
            vec![
                applied(first),
                review,
                (w("st-answer"), Some(w("st-answer-body")), Step::Next),
            ]
        }
    }
}

#[component]
pub fn StatusPage(
    form: StatusForm,
    #[prop(into)] name: Signal<String>,
    phone: bool,
    #[prop(into)] offline: Signal<bool>,
    on_withdraw: Callback<()>,
    /// Accepted: Open ticket (P1.07).
    on_ticket: Callback<()>,
    on_retry: Callback<()>,
    on_back: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let banner = move || {
        let lang = ui.lang.get();
        let StatusState::Ready(a) = form.state.get() else {
            return None;
        };
        if offline.get() {
            let mut x = FluentArgs::new();
            x.set("time", form.at.get());
            return Some(
                view! {
                    <p class="form-message t-label-regular" role="status">
                        <IconView icon=Icon::Offline size=18 />
                        <span>{t(lang, "st-offline", Some(&x))}</span>
                    </p>
                }
                .into_any(),
            );
        }
        if a.status != "withdrawn" {
            return None;
        }
        let line = match a.closes_on.as_deref().and_then(Day::parse) {
            Some(d) if a.open => {
                let mut x = FluentArgs::new();
                x.set("day", d.short_with_weekday(lang));
                t(lang, "st-withdrawn-until", Some(&x))
            }
            _ if a.open => t(lang, "st-withdrawn-open", None),
            _ => t(lang, "st-withdrawn-closed", None),
        };
        Some(
            view! {
                <p class="form-message form-message-success t-label-regular" role="status">
                    <IconView icon=Icon::Check size=18 /><span>{line}</span>
                </p>
            }
            .into_any(),
        )
    };
    let body = move || {
        let lang = ui.lang.get();
        match form.state.get() {
            StatusState::Loading => view! {
                <div class="ap-loading">{(0..4).map(|_| view! { <SkeletonRow /> }).collect_view()}</div>
            }
            .into_any(),
            StatusState::Error(code) => load_error(lang, "st-error", code, on_retry),
            StatusState::Ready(a) => {
                let list = steps(lang, &a)
                    .into_iter()
                    .enumerate()
                    .map(|(n, (title, line, step))| {
                        view! {
                            <li class="wpg-step" style=format!("--n: {n}") class:st-now=step == Step::Now class:st-next=step == Step::Next>
                                <span class="wpg-via" aria-hidden="true"></span>
                                <span class="t-label wpg-when">{title}</span>
                                {line.map(|l| view! { <span class="t-body wpg-step-title">{l}</span> })}
                            </li>
                        }
                    })
                    .collect_view();
                view! {
                    <p class="t-label wpg-kind">{t(lang, "st-yours", None)}</p>
                    <ol class="wpg-steps">{list}</ol>
                    {own_place(lang, &a.place_in)}
                }
                .into_any()
            }
        }
    };
    let can_withdraw = Memo::new(move |_| {
        form.state.with(|s| {
            matches!(s, StatusState::Ready(a) if matches!(a.status.as_str(), "sent" | "waiting" | "accepted"))
        })
    });
    let accepted = Memo::new(move |_| {
        form.state
            .with(|s| matches!(s, StatusState::Ready(a) if a.status == "accepted"))
    });
    let failed = move || {
        form.failed.get().map(|code| {
            let mut x = FluentArgs::new();
            x.set("code", code);
            view! {
                <p class="form-message form-message-error t-label-regular" role="alert">
                    <IconView icon=Icon::Alert size=18 />
                    <span>{t(ui.lang.get(), "st-withdraw-failed", Some(&x))}</span>
                </p>
            }
        })
    };
    view! {
        <div class="af ap st" class:af-phone=phone>
            {phone.then(|| view! {
                <nav class="auth-nav give-nav">
                    <IconButton icon=Icon::Back label=tr("go-back") on_click=on_back />
                </nav>
            })}
            <h1 class="t-large-title af-title" dir="auto">{name}</h1>
            {banner}
            {body}
            <Show when=move || can_withdraw.get()>
                <div class="st-withdraw">
                    <Show when=move || accepted.get()>
                        <Button label=tr("st-open-ticket") on_click=on_ticket />
                    </Show>
                    <Button label=tr("st-withdraw") kind=ButtonKind::Quiet disabled=offline
                        on_click=Callback::new(move |_| {
                            form.failed.set(None);
                            form.confirm.set(true);
                        }) />
                </div>
            </Show>
        </div>
        <Sheet open=form.confirm title=tr("st-withdraw-title") body=tr("st-withdraw-body")
            form=true confirm_dialog=true actions_start=true
            actions=Box::new(move || view! {
                <Button label=tr("ws-keep") kind=ButtonKind::Quiet on_click=Callback::new(move |_| form.confirm.set(false)) />
                <Button label=tr("st-withdraw-yes") kind=ButtonKind::Destructive busy=form.busy on_click=on_withdraw />
            }.into_any())>
            {failed}
        </Sheet>
    }
}

/// `#st-*`: Figma's Embedded Systems application.
#[cfg(debug_assertions)]
pub fn sample(form: &StatusForm, state: &str) {
    let status = match state {
        "accepted" | "waiting" | "declined" | "withdrawn" => state,
        "freed" => "declined",
        "group" => "accepted",
        _ => "sent",
    };
    let answered = matches!(status, "accepted" | "declined" | "waiting");
    form.state.set(match state {
        "loading" => StatusState::Loading,
        "error" => StatusState::Error("D-503".into()),
        _ => StatusState::Ready(MyApplication {
            status: status.into(),
            sent_at: "2026-12-04T21:14".into(),
            answered_at: answered.then(|| "2026-12-07".into()),
            reviewed_on: (state == "reviewed").then(|| "2026-12-07".into()),
            withdrawn_at: (state == "withdrawn").then(|| "2026-12-07T10:12".into()),
            place: (state == "waiting").then_some(2),
            seats: (state == "declined").then_some(24),
            applications: (state == "declined").then_some(61),
            place_in: if state == "group" {
                serde_json::from_value(serde_json::json!({
                    "group": { "name": "A", "room": "A103", "instructors": ["Lina Kaci", "Dr. Samir Belaid"] },
                    "team": { "n": 3, "mentor": "Yacine Boudiaf" } }))
                .unwrap()
            } else {
                OwnPlace::default()
            },
            freed: state == "freed",
            open: true,
            closes_on: Some("2026-12-10".into()),
        }),
    });
    form.at.set("09:40".into());
    form.confirm.set(state.starts_with("withdrawing"));
    if state == "withdrawingfailed" {
        form.failed.set(Some("D-503".into()));
    }
    form.open.set(true);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places() {
        let en = |n| ordinal(Lang::En, n);
        assert_eq!(
            [en(1), en(2), en(3), en(4), en(11), en(12), en(21), en(113)],
            ["1st", "2nd", "3rd", "4th", "11th", "12th", "21st", "113th"]
        );
        assert_eq!(ordinal(Lang::Fr, 1), "1re");
    }

    #[test]
    fn moments() {
        assert_eq!(moment(Lang::En, "2026-12-04T21:14"), "Fri 4 Dec, 21:14");
        assert_eq!(moment(Lang::En, "2026-12-07"), "Mon 7 Dec");
    }
}
