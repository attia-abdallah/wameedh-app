//! P2.01 A published workshop in Workshop management (78:203, PC 142:52871): its next session,
//! then what this person's powers open in it, a row each (R15). A tool not built yet has no
//! row; each comes with its feature.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::workshops::{Applied, Came, ManagedWorkshop, Reminds, TaskCount};

use crate::app::Ui;
use crate::controls::{IconButton, ListCard, ListRow, RowEnd};
use crate::i18n::{Sentences, t};
use crate::icons::Icon;
use crate::screens::contacts::{not_loaded, offline_line};
use crate::screens::task_words::{count, group_named, sentences, team_line};
use crate::shared::load::Load;

pub type ManageState = Load<ManagedWorkshop>;

fn comma(lang: Lang) -> &'static str {
    if lang == Lang::Ar { "، " } else { ", " }
}

/// "Session 1 tomorrow, 14:00, A103. 24 accepted of 61", or "Ended Sat 28 Nov. …".
pub fn manage_line(lang: Lang, w: &ManagedWorkshop) -> Option<String> {
    let mut a = FluentArgs::new();
    let short = |d: &str| Day::parse(d).map(|d| d.short_with_weekday(lang));
    let when = match &w.next {
        Some(s) => {
            let today = Day::parse(&w.today);
            let day = match (Day::parse(&s.day), today) {
                (Some(d), Some(t_)) if d <= t_ => t(lang, "wpg-in-today", None),
                (Some(d), Some(t_)) if d == t_.add_days(1) => t(lang, "wpg-in-tomorrow", None),
                _ => short(&s.day).unwrap_or_default(),
            };
            let parts: Vec<String> = [Some(day), s.starts.clone(), s.room.clone()]
                .into_iter()
                .flatten()
                .collect();
            a.set("n", s.n);
            a.set("day", parts.join(comma(lang)));
            Some(t(lang, "mw-next", Some(&a)))
        }
        None => w.last.as_deref().and_then(short).map(|d| {
            a.set("day", d);
            t(lang, "wm-ended", Some(&a))
        }),
    };
    let accepted = w.applications.filter(|p| p.all > 0).map(|p| {
        let mut a = FluentArgs::new();
        a.set("accepted", p.accepted);
        a.set("all", p.all);
        t(lang, "mw-accepted", Some(&a))
    });
    let parts: Vec<String> = [when, accepted].into_iter().flatten().collect();
    (!parts.is_empty()).then(|| parts.sentences())
}

/// "61, 24 accepted, 4 on the waiting list"; what is none isn't said.
pub fn applied_line(lang: Lang, p: Applied) -> String {
    if p.all == 0 {
        return t(lang, "mw-nobody", None);
    }
    [
        ("mw-applied", p.all),
        ("mw-n-accepted", p.accepted),
        ("mw-n-waiting", p.waiting),
    ]
    .into_iter()
    .filter(|(_, n)| *n > 0)
    .map(|(key, n)| {
        let mut a = FluentArgs::new();
        a.set("n", n);
        t(lang, key, Some(&a))
    })
    .collect::<Vec<_>>()
    .join(comma(lang))
}

/// "45 to send", or that everyone knows.
pub fn results_line(lang: Lang, p: Applied) -> String {
    let mut a = FluentArgs::new();
    a.set("n", p.to_send);
    t(
        lang,
        if p.to_send > 0 {
            "rs-to-send"
        } else {
            "rs-nothing-left"
        },
        Some(&a),
    )
}

/// "2 groups, 3 instructors", without what there is none of.
pub fn groups_line(lang: Lang, w: &ManagedWorkshop) -> Option<String> {
    let said: Vec<String> = [
        ("mw-n-groups", w.groups),
        ("mw-n-instructors", w.instructors),
    ]
    .into_iter()
    .filter(|(_, n)| *n > 0)
    .map(|(key, n)| {
        let mut a = FluentArgs::new();
        a.set("n", n);
        t(lang, key, Some(&a))
    })
    .collect();
    (!said.is_empty()).then(|| said.join(comma(lang)))
}

/// "A day before and an hour before each session".
pub fn reminds_line(lang: Lang, r: Reminds) -> String {
    let key = match (r.day, r.hour) {
        (true, true) => "rm-line-both",
        (true, false) => "rm-line-day",
        (false, true) => "rm-line-hour",
        (false, false) => "rm-line-none",
    };
    t(lang, key, None)
}

/// "Session 1: 21 present", or that nobody was marked yet.
pub fn came_line(lang: Lang, c: Came) -> String {
    if c.n == 0 {
        return t(lang, "mw-came-none", None);
    }
    let mut a = FluentArgs::new();
    a.set("n", c.n.to_string());
    a.set("present", c.present);
    t(lang, "mw-came", Some(&a))
}

/// "5 tasks, 9 hand-ins to check".
fn tasks_line(lang: Lang, n: TaskCount) -> String {
    if n.all == 0 {
        return t(lang, "te-none", None);
    }
    let check = (n.to_check > 0).then(|| count(lang, "mw-n-check", n.to_check));
    let said: Vec<String> = [count(lang, "mw-n-tasks", n.all)]
        .into_iter()
        .chain(check)
        .collect();
    said.join(comma(lang))
}

#[component]
pub fn WorkshopManage(
    /// Known from the list before the rest is read; empty from an address.
    #[prop(into)]
    name: Signal<String>,
    #[prop(into)] state: Signal<ManageState>,
    #[prop(into)] offline: Signal<bool>,
    #[prop(into)] loaded_at: Signal<Option<String>>,
    on_applications: Callback<()>,
    on_groups: Callback<()>,
    on_results: Callback<()>,
    /// P2.06 and P2.07, then P2.08.
    on_check_in: Callback<()>,
    on_attendance: Callback<()>,
    /// P2.09 and P2.10.
    on_message: Callback<()>,
    on_reminders: Callback<()>,
    /// P2.12.
    on_coming: Callback<()>,
    /// P2.13.
    on_team: Callback<()>,
    /// P2.17.
    on_activity: Callback<()>,
    /// P3.04, then the group someone teaches and the team they mentor (P3.06).
    on_tasks: Callback<()>,
    on_my_group: Callback<String>,
    on_my_team: Callback<String>,
    /// Its certificate design (P4.01), with the power to see designs.
    #[prop(into)]
    sees_design: Signal<bool>,
    on_design: Callback<()>,
    /// P4.02, with the power to see certificates.
    #[prop(into)]
    sees_certificates: Signal<bool>,
    on_certificates: Callback<()>,
    on_edit: Callback<()>,
    on_retry: Callback<()>,
    on_back: Callback<()>,
    phone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let title = move || match state.get() {
        Load::Ready(w) => w.name,
        _ => name.get(),
    };
    let body = move || {
        let lang = ui.lang.get();
        match state.get() {
            Load::Loading => view! {
                <div class="wm-loading">{(0..5).map(|_| view! { <crate::controls::SkeletonRow /> }).collect_view()}</div>
            }
            .into_any(),
            Load::Error(code) => not_loaded(lang, "mw-error", code, on_retry),
            Load::Ready(w) => view! {
                {manage_line(lang, &w).map(|l| view! { <p class="mw-line t-body">{l}</p> })}
                <ListCard>
                    {w.applications.map(|p| view! {
                        <ListRow title=t(lang, "mw-applications", None) caption=applied_line(lang, p)
                            end=RowEnd::Chevron on_click=on_applications />
                    })}
                    {w.applications.filter(|p| p.accepted + p.waiting + p.to_send > 0).map(|p| view! {
                        <ListRow title=t(lang, "rs-title", None) caption=results_line(lang, p)
                            end=RowEnd::Chevron on_click=on_results />
                    })}
                    {w.applications.map(|_| match groups_line(lang, &w) {
                        Some(line) => view! {
                            <ListRow title=t(lang, "gr-title", None) caption=line end=RowEnd::Chevron on_click=on_groups />
                        }
                        .into_any(),
                        None => view! {
                            <ListRow title=t(lang, "gr-title", None) end=RowEnd::Chevron on_click=on_groups />
                        }
                        .into_any(),
                    })}
                    {w.attendance.map(|c| view! {
                        <ListRow title=t(lang, "tool-checkin", None) end=RowEnd::Chevron on_click=on_check_in />
                        <ListRow title=t(lang, "dr-attendance", None) caption=came_line(lang, c) end=RowEnd::Chevron on_click=on_attendance />
                    })}
                    {w.tasks.map(|n| view! {
                        <ListRow title=t(lang, "te-title", None) caption=tasks_line(lang, n) end=RowEnd::Chevron on_click=on_tasks />
                    })}
                    {w.my_groups.iter().map(|g| {
                        let id = g.id.clone();
                        let people = count(lang, "mw-n-people", g.people);
                        view! {
                            <ListRow title=t(lang, "mw-my-group", None) caption=[group_named(lang, &g.name), people].join(comma(lang))
                                end=RowEnd::Chevron on_click=Callback::new(move |()| on_my_group.run(id.clone())) />
                        }
                    }).collect_view()}
                    {w.my_teams.iter().map(|m| {
                        let id = m.id.clone();
                        let left = (m.to_check > 0).then(|| count(lang, "mw-n-check", m.to_check));
                        view! {
                            <ListRow title=t(lang, "mw-my-team", None) caption=sentences([team_line(lang, m)].into_iter().chain(left))
                                end=RowEnd::Chevron on_click=Callback::new(move |()| on_my_team.run(id.clone())) />
                        }
                    }).collect_view()}
                    {w.messages.then(|| view! {
                        <ListRow title=t(lang, "wms-row", None) end=RowEnd::Chevron on_click=on_message />
                    })}
                    {w.reminders.map(|r| view! {
                        <ListRow title=t(lang, "rm-title", None) caption=reminds_line(lang, r) end=RowEnd::Chevron on_click=on_reminders />
                    })}
                    {(w.answers && w.next.is_some()).then(|| view! {
                        <ListRow title=t(lang, "wc-title", None) end=RowEnd::Chevron on_click=on_coming />
                    })}
                    {sees_certificates.get().then(|| view! {
                        <ListRow title=t(lang, "tool-certificates", None) end=RowEnd::Chevron on_click=on_certificates />
                    })}
                    {sees_design.get().then(|| view! {
                        <ListRow title=t(lang, "cd-title", None) end=RowEnd::Chevron on_click=on_design />
                    })}
                    {w.team.map(|n| {
                        let mut a = FluentArgs::new();
                        a.set("n", n);
                        view! {
                            <ListRow title=t(lang, "tm-title", None) caption=t(lang, "tm-count", Some(&a)) end=RowEnd::Chevron on_click=on_team />
                        }
                    })}
                    {w.edits.then(|| view! {
                        <ListRow title=t(lang, "mw-edit", None) end=RowEnd::Chevron on_click=on_edit />
                    })}
                    {w.activity.then(|| view! {
                        <ListRow title=t(lang, "act-title", None) end=RowEnd::Chevron on_click=on_activity />
                    })}
                </ListCard>
            }
            .into_any(),
        }
    };
    let ready = move || state.with(|s| matches!(s, Load::Ready(_)));
    let offline_note =
        move || (offline.get() && ready()).then(|| offline_line(ui.lang.get(), loaded_at.get()));
    let back =
        move || view! { <IconButton icon=Icon::Back label=tr("go-back") on_click=on_back /> };
    view! {
        <div class="wm mw" class:wm-phone=phone>
            {phone.then(|| view! { <nav class="auth-nav give-nav">{back()}</nav> })}
            <div class="wm-head">
                {(!phone).then(back)}
                <h1 class="t-large-title" dir="auto">{title}</h1>
            </div>
            {offline_note}
            {body}
        </div>
    }
}

/// `#managed-*`.
#[cfg(debug_assertions)]
#[component]
pub fn ManagePreview(state: String) -> impl IntoView {
    use crate::screens::shell::{PcShell, Tool, use_pc};
    use wameedh_supa::learning::TeamWords;
    use wameedh_supa::workshops::{MyGroup, NextSession};
    let alert_system = |lang| match lang {
        Lang::En => "The alert system",
        Lang::Fr => "Le système d’alerte",
        Lang::Ar => "نظام الإنذار",
    };
    let ui = expect_context::<Ui>();
    let pc = use_pc().get_untracked();
    let title = move || match ui.lang.get() {
        Lang::En => "Embedded Systems",
        Lang::Fr => "Systèmes embarqués",
        Lang::Ar => "الأنظمة المدمجة",
    };
    let kind = state.clone();
    let now = Signal::derive(move || match kind.as_str() {
        "loading" => Load::Loading,
        "error" => Load::Error("D-503".into()),
        k => Load::Ready(ManagedWorkshop {
            id: "embedded".into(),
            name: title().into(),
            today: "2026-12-07".into(),
            next: (k != "ended").then(|| NextSession {
                n: 1,
                day: "2026-12-08".into(),
                starts: Some("14:00".into()),
                room: Some("A103".into()),
            }),
            last: Some("2026-12-22".into()),
            attendance: match k {
                "editonly" => None,
                "none" => Some(Came { n: 0, present: 0 }),
                _ => Some(Came { n: 1, present: 21 }),
            },
            activity: k != "mentor",
            answers: !matches!(k, "editonly" | "mentor"),
            groups: if k == "none" { 0 } else { 2 },
            instructors: if k == "none" { 0 } else { 3 },
            team: (k != "mentor").then_some(if k == "none" { 0 } else { 4 }),
            edits: k != "mentor",
            messages: !matches!(k, "editonly" | "mentor"),
            reminders: (!matches!(k, "editonly" | "mentor")).then_some(Reminds {
                day: true,
                hour: true,
            }),
            applications: match k {
                "editonly" | "mentor" => None,
                "none" => Some(Applied {
                    all: 0,
                    accepted: 0,
                    waiting: 0,
                    to_send: 0,
                }),
                _ => Some(Applied {
                    all: 61,
                    accepted: 24,
                    waiting: 4,
                    to_send: if k == "ended" { 0 } else { 28 },
                }),
            },
            tasks: (!matches!(k, "editonly" | "mentor")).then_some(match k {
                "none" => TaskCount::default(),
                _ => TaskCount {
                    all: 5,
                    to_check: 9,
                },
            }),
            my_groups: if k == "mentor" {
                vec![MyGroup {
                    id: "a".into(),
                    name: "A".into(),
                    people: 12,
                }]
            } else {
                Vec::new()
            },
            my_teams: if k == "mentor" {
                vec![TeamWords {
                    id: "t4".into(),
                    n: 4,
                    job: Some(alert_system(ui.lang.get()).into()),
                    to_check: 2,
                    ..TeamWords::default()
                }]
            } else {
                Vec::new()
            },
        }),
    });
    let name = Signal::derive(move || title().to_string());
    let nothing = Callback::new(|()| ());
    let offline = state == "offline";
    let screen = view! {
        <WorkshopManage name=name state=now offline=Signal::stored(offline)
            loaded_at=Signal::stored(Some("09:40".to_string()))
            on_applications=nothing on_groups=nothing on_results=nothing on_check_in=nothing on_attendance=nothing on_message=nothing on_reminders=nothing on_coming=nothing on_team=nothing on_activity=nothing
            on_tasks=nothing on_my_group=Callback::new(|_| ()) on_my_team=Callback::new(|_| ())
            sees_design=Signal::stored(state != "editonly" && state != "mentor") on_design=nothing sees_certificates=Signal::stored(state != "editonly" && state != "mentor") on_certificates=nothing on_edit=nothing on_retry=nothing on_back=nothing phone=!pc />
    };
    if !pc {
        return screen.into_any();
    }
    view! {
        <PcShell expanded=RwSignal::new(true)
            tools=Signal::stored(vec![Tool::WorkshopManagement, Tool::CheckIn])
            selected=RwSignal::new("workshop-management")>
            {screen}
        </PcShell>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::*;
    use wameedh_supa::workshops::NextSession;

    fn sample() -> ManagedWorkshop {
        ManagedWorkshop {
            id: "x".into(),
            name: "Embedded Systems".into(),
            today: "2026-12-07".into(),
            next: Some(NextSession {
                n: 1,
                day: "2026-12-08".into(),
                starts: Some("14:00".into()),
                room: Some("A103".into()),
            }),
            last: Some("2026-11-28".into()),
            applications: Some(Applied {
                all: 61,
                accepted: 24,
                waiting: 4,
                to_send: 28,
            }),
            attendance: None,
            messages: false,
            reminders: None,
            answers: false,
            groups: 0,
            instructors: 0,
            team: None,
            activity: false,
            edits: false,
            tasks: None,
            my_teams: Vec::new(),
            my_groups: Vec::new(),
        }
    }

    /// Without the marks that keep a number in its place in Arabic.
    fn plain(said: &str) -> String {
        said.replace(['\u{2068}', '\u{2069}'], "")
    }

    #[test]
    fn the_line_under_its_name() {
        let mut w = sample();
        assert_eq!(
            manage_line(Lang::En, &w).map(|l| plain(&l)).as_deref(),
            Some("Session 1 tomorrow, 14:00, A103. 24 accepted of 61")
        );
        w.next = None;
        w.applications = None;
        assert_eq!(
            manage_line(Lang::En, &w).map(|l| plain(&l)).as_deref(),
            Some("Ended Sat 28 Nov")
        );
        w.last = None;
        assert_eq!(manage_line(Lang::En, &w), None);
    }

    #[test]
    fn its_applications() {
        let p = sample().applications.unwrap();
        assert_eq!(
            plain(&applied_line(Lang::En, p)),
            "61, 24 accepted, 4 on the waiting list"
        );
        assert_eq!(plain(&results_line(Lang::En, p)), "28 to send");
        let few = Applied {
            accepted: 0,
            waiting: 0,
            ..p
        };
        assert_eq!(applied_line(Lang::En, few), "61");
        assert_eq!(
            applied_line(Lang::En, Applied { all: 0, ..few }),
            "Nobody yet"
        );
    }
}
