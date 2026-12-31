//! P2.17 Activity (80:1540, PC 142:53956; loading 142:52357, empty 142:52418, error
//! 142:52466): what was done in a workshop, by whom and when, newest first.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::activity::{Activity, Done};

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, ListCard, SkeletonRow, StateBlock};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::contacts::{day, not_loaded, offline_line};
use crate::screens::door::Head;
use crate::shared::load::Load;

pub type ActivityState = Load<Activity>;

fn comma(lang: Lang) -> &'static str {
    if lang == Lang::Ar { "، " } else { ", " }
}

fn year(today: &str) -> i32 {
    today.get(..4).and_then(|y| y.parse().ok()).unwrap_or(0)
}

/// "the name, the audience and the seats".
fn listed(lang: Lang, mut words: Vec<String>) -> String {
    let Some(last) = words.pop() else {
        return t(lang, "act-part-other", None);
    };
    if words.is_empty() {
        return last;
    }
    let mut a = FluentArgs::new();
    a.set("first", words.join(comma(lang)));
    a.set("second", last);
    t(lang, "rm-both", Some(&a))
}

/// "Mahdi Haddad accepted 6 people".
pub fn sentence(lang: Lang, d: &Done, today: &str) -> String {
    let mut a = FluentArgs::new();
    a.set(
        "by",
        d.by.clone().unwrap_or_else(|| t(lang, "act-app", None)),
    );
    let who = d.person.clone().unwrap_or_else(|| {
        let mut n = FluentArgs::new();
        n.set("n", d.people.unwrap_or(0));
        t(lang, "act-people", Some(&n))
    });
    a.set("who", who);
    a.set("n", d.n.unwrap_or(0).to_string());
    let place: Vec<String> = [
        d.day.as_deref().map(|x| day(lang, x, year(today))),
        d.starts.clone(),
        d.room.clone(),
    ]
    .into_iter()
    .flatten()
    .collect();
    a.set("place", place.join(comma(lang)));
    let parts = d.parts.iter().map(|p| {
        let key = match p.as_str() {
            "name" => "act-part-name",
            "words" => "act-part-words",
            "picture" => "act-part-picture",
            "audience" => "act-part-audience",
            "room" => "act-part-room",
            "seats" => "act-part-seats",
            "closing" => "act-part-closing",
            "reminders" => "act-part-reminders",
            _ => "act-part-other",
        };
        t(lang, key, None)
    });
    a.set("parts", listed(lang, parts.collect()));
    let key = match d.kind.as_str() {
        "published" => "act-published",
        "archived" => "act-archived",
        "unarchived" => "act-unarchived",
        "session_added" => "act-session-added",
        "session_removed" => "act-session-removed",
        "session_moved" => "act-session-moved",
        "session_changed" => "act-session-changed",
        "accepted" => "act-accepted",
        "waiting" => "act-waiting",
        "declined" => "act-declined",
        "applicant_added" => "act-applicant-added",
        "seat_freed" => "act-seat-freed",
        "let_in" => "act-let-in",
        "results_sent" => "act-results-sent",
        "present" => "act-present",
        "absent" => "act-absent",
        "justified" => "act-justified",
        "unmarked" => "act-unmarked",
        "message" => "act-message",
        "reminder" => "act-reminder",
        "email" => "act-email",
        "design" => "act-design",
        "certificate_added" => "act-certificate-added",
        "certificate_confirmed" => "act-certificate-confirmed",
        "certificate_withdrawn" => "act-certificate-withdrawn",
        "team_added" => "act-team-added",
        "team_removed" => "act-team-removed",
        "team_leads" => "act-team-leads",
        "team_led" => "act-team-led",
        "team_changed" => "act-team-changed",
        "team_powers" => "act-team-powers",
        _ => "act-changed",
    };
    t(lang, key, Some(&a))
}

/// "Mon 7 Dec, 17:40".
fn at(lang: Lang, d: &Done, today: &str) -> String {
    let (on, time) = d.at.split_once(' ').unwrap_or((&d.at, ""));
    format!("{}{}{time}", day(lang, on, year(today)), comma(lang))
}

#[component]
pub fn ActivityPage(
    #[prop(into)] state: Signal<ActivityState>,
    #[prop(into)] offline: Signal<bool>,
    #[prop(into)] loaded_at: Signal<Option<String>>,
    /// Older ones are being read, and why they weren't.
    #[prop(into)]
    older: Signal<bool>,
    #[prop(into)] failed: Signal<Option<String>>,
    on_older: Callback<()>,
    on_retry: Callback<()>,
    on_back: Callback<()>,
    phone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |key: &'static str| Signal::derive(move || t(ui.lang.get(), key, None));
    let name = move || match state.get() {
        Load::Ready(a) => Some(a.name),
        _ => None,
    };
    let body = move || {
        let lang = ui.lang.get();
        match state.get() {
            Load::Loading => view! {
                <div class="wm-loading act-loading">{(0..6).map(|_| view! { <SkeletonRow /> }).collect_view()}</div>
            }
            .into_any(),
            Load::Error(code) => not_loaded(lang, "act-error", code, on_retry),
            Load::Ready(a) if a.entries.is_empty() => view! {
                <StateBlock icon=Icon::Workshop title=tr("act-none") body=tr("act-none-body") />
            }
            .into_any(),
            Load::Ready(a) => view! {
                <ListCard>
                    {a.entries.iter().map(|d| view! {
                        <div class="row">
                            <span class="row-text">
                                <span class="row-title t-body">{sentence(lang, d, &a.today)}</span>
                                <span class="row-caption t-label-regular">{at(lang, d, &a.today)}</span>
                            </span>
                        </div>
                    }).collect_view()}
                </ListCard>
                {a.next.is_some().then(|| view! {
                    <div class="rm-now">
                        {move || failed.get().map(|code| {
                            let mut a = FluentArgs::new();
                            a.set("code", code);
                            view! {
                                <p class="form-message form-message-error t-label-regular" role="alert">
                                    <IconView icon=Icon::Alert size=18 /><span>{t(lang, "act-older-error", Some(&a))}</span>
                                </p>
                            }
                        })}
                        <Button label=tr("act-older") kind=ButtonKind::Secondary busy=older disabled=offline on_click=on_older />
                    </div>
                })}
            }
            .into_any(),
        }
    };
    view! {
        <div class="wm mw" class:wm-phone=phone>
            <Head title=tr("act-title") on_back=on_back phone=phone />
            {move || name().map(|n| view! { <p class="mw-line t-body" dir="auto">{n}</p> })}
            {move || (offline.get() && state.with(|s| matches!(s, Load::Ready(_))))
                .then(|| offline_line(ui.lang.get(), loaded_at.get()))}
            {body}
        </div>
    }
}

#[cfg(any(test, debug_assertions))]
fn sample() -> Vec<Done> {
    let one = |id, kind: &str, by: &str, at: &str| Done {
        id,
        kind: kind.into(),
        by: Some(by.into()),
        at: at.into(),
        ..Done::default()
    };
    vec![
        Done {
            people: Some(6),
            ..one(4, "accepted", "Mahdi Haddad", "2026-12-07 17:40")
        },
        Done {
            n: Some(3),
            room: Some("Lab B12".into()),
            ..one(3, "session_moved", "Lina Kaci", "2026-12-06 20:12")
        },
        Done {
            person: Some("Karim Ait Ali".into()),
            people: Some(1),
            ..one(2, "declined", "Mahdi Haddad", "2026-12-06 20:05")
        },
        one(1, "published", "Lina Kaci", "2026-12-03 16:30"),
    ]
}

/// Every kind there is, for reading the sentences in each language.
#[cfg(debug_assertions)]
fn every() -> Vec<Done> {
    let kinds = [
        "archived",
        "unarchived",
        "changed",
        "session_added",
        "session_removed",
        "session_changed",
        "session_moved",
        "waiting",
        "applicant_added",
        "results_sent",
        "present",
        "absent",
        "justified",
        "unmarked",
        "message",
        "reminder",
        "email",
        "design",
        "certificate_added",
        "certificate_confirmed",
        "certificate_withdrawn",
        "team_added",
        "team_removed",
        "team_leads",
        "team_led",
        "team_changed",
        "team_powers",
    ];
    kinds
        .iter()
        .enumerate()
        .map(|(i, k)| Done {
            id: i as i64,
            kind: (*k).into(),
            at: "2025-12-06 20:12".into(),
            by: (i > 0).then(|| "Lina Kaci".into()),
            person: (k.starts_with("team") || i % 2 == 0).then(|| "Karim Ait Ali".into()),
            people: Some(12),
            n: Some(3),
            day: Some("2026-12-22".into()),
            starts: Some("14:00".into()),
            room: Some("Lab B12".into()),
            parts: vec!["name".into(), "audience".into(), "seats".into()],
        })
        .collect()
}

#[cfg(debug_assertions)]
#[component]
pub fn ActivityPreview(state: String) -> impl IntoView {
    let k = state.clone();
    let now = Signal::derive(move || match k.as_str() {
        "loading" => Load::Loading,
        "error" => Load::Error("D-503".into()),
        k => Load::Ready(Activity {
            id: "w".into(),
            name: "Embedded Systems".into(),
            today: "2026-12-07".into(),
            entries: match k {
                "empty" => vec![],
                "every" => every(),
                _ => sample(),
            },
            next: matches!(k, "older" | "oldererror" | "reading").then(|| "x".into()),
        }),
    });
    let is = |s: &str| state == s;
    let (offline, reading) = (is("offline"), is("reading"));
    let failed = is("oldererror").then(|| "D-503".to_string());
    crate::screens::door::sample::framed("workshop-management", move |phone| {
        view! {
            <ActivityPage state=now offline=Signal::stored(offline) older=Signal::stored(reading)
                failed=Signal::stored(failed.clone()) loaded_at=Signal::stored(Some("09:40".to_string()))
                on_older=Callback::new(|()| ()) on_retry=Callback::new(|()| ())
                on_back=Callback::new(|()| ()) phone=phone />
        }
        .into_any()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn said(lang: Lang, d: &Done) -> String {
        sentence(lang, d, "2026-12-07").replace(['\u{2068}', '\u{2069}'], "")
    }

    #[test]
    fn says_what_figma_says() {
        let lines: Vec<String> = sample().iter().map(|d| said(Lang::En, d)).collect();
        assert_eq!(
            lines,
            [
                "Mahdi Haddad accepted 6 people",
                "Lina Kaci moved session 3 to Lab B12",
                "Mahdi Haddad declined Karim Ait Ali",
                "Lina Kaci published the workshop",
            ]
        );
        assert_eq!(at(Lang::En, &sample()[0], "2026-12-07"), "Mon 7 Dec, 17:40");
        assert_eq!(
            at(Lang::En, &sample()[0], "2027-01-07"),
            "Mon 7 Dec 2026, 17:40"
        );
    }

    #[test]
    fn names_the_parts_that_changed() {
        let d = Done {
            kind: "changed".into(),
            parts: vec!["name".into(), "audience".into(), "seats".into()],
            ..Done::default()
        };
        assert_eq!(
            said(Lang::En, &d),
            "The app changed the name, the audience and the seats"
        );
    }
}
