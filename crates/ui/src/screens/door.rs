//! The door of a workshop, shared by Scanner (P2.06), Check in by hand (P2.07) and Attendance
//! (P2.08): what they show, what they ask for, and their words. The page around them is
//! `app/door.rs`.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::door::{
    Answer, Door, DoorPerson, DoorSession, DoorWorkshop, Entry, Found, State,
};

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, IconButton, ListCard, ListRow, RowEnd, SkeletonRow, StateBlock,
};
use crate::i18n::{Sentences, t};
use crate::icons::{Icon, IconView};
use crate::screens::contacts::not_loaded;
use crate::shared::load::Load;

pub type DoorState = Load<Door>;

/// Which of a workshop's three door pages is open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    Scan,
    Hand,
    Attendance,
}

/// What a scan, or a person picked, came to.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Seen {
    pub answer: Answer,
    /// What was asked, to ask again with "anyway", "here" or "move".
    pub entry: Entry,
    /// Kept on this device until there is a connection.
    pub waits: bool,
    /// A member's QR that isn't on the list this device has, and no connection to ask.
    pub not_listed: bool,
}

/// Something done at the door that the server doesn't know yet, in order.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Waiting {
    pub workshop: String,
    pub session: String,
    pub what: What,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum What {
    In(Entry),
    Mark {
        people: Vec<String>,
        status: Option<String>,
        reason: Option<String>,
    },
}

/// What the pages share.
#[derive(Clone, Copy)]
pub struct Look {
    pub state: RwSignal<DoorState>,
    pub loaded_at: RwSignal<Option<String>>,
    pub session: RwSignal<Option<String>>,
    /// The group they scan for: not asked yet, or any.
    pub grp: RwSignal<Option<Option<String>>>,
    pub waiting: RwSignal<Vec<Waiting>>,
    /// Why what waits isn't saved, when it isn't the connection.
    pub failed: RwSignal<Option<String>>,
    pub seen: RwSignal<Option<Seen>>,
    pub query: RwSignal<String>,
    /// Whom the server found; None while it looks.
    pub found: RwSignal<Option<Vec<Found>>>,
    /// Who was just checked in by hand, and when.
    pub done: RwSignal<Option<(String, String)>>,
    /// Now, "2026-12-08" and "13:56", Algeria time.
    pub now: RwSignal<(String, String)>,
}

impl Look {
    pub fn new() -> Self {
        Self {
            state: RwSignal::new(Load::Loading),
            loaded_at: RwSignal::new(None),
            session: RwSignal::new(None),
            grp: RwSignal::new(None),
            waiting: RwSignal::new(Vec::new()),
            failed: RwSignal::new(None),
            seen: RwSignal::new(None),
            query: RwSignal::new(String::new()),
            found: RwSignal::new(Some(Vec::new())),
            done: RwSignal::new(None),
            now: RwSignal::new((String::new(), String::new())),
        }
    }

    pub fn door(self) -> Option<Door> {
        match self.state.get() {
            Load::Ready(d) => Some(d),
            _ => None,
        }
    }

    /// How many of this workshop's changes wait for a connection.
    pub fn waits(self) -> usize {
        let id = self.door().map(|d| d.id).unwrap_or_default();
        self.waiting
            .with(|w| w.iter().filter(|w| w.workshop == id).count())
    }
}

#[derive(Clone, Copy)]
pub struct Acts {
    /// What a QR in front of the camera says.
    pub on_code: Callback<String>,
    /// Someone by hand, or the same person again with "anyway", "here" or "move".
    pub on_entry: Callback<Entry>,
    /// A member number typed.
    pub on_number: Callback<String>,
    /// People, "present", "absent" or "justified" (none takes it back), and why.
    pub on_mark: Callback<(Vec<String>, Option<String>, Option<String>)>,
    pub on_view: Callback<View>,
    /// Sends what waits.
    pub on_send: Callback<()>,
    pub on_retry: Callback<()>,
    pub on_back: Callback<()>,
}

fn args<const N: usize>(pairs: [(&'static str, String); N]) -> FluentArgs<'static> {
    let mut a = FluentArgs::new();
    for (k, v) in pairs {
        a.set(k, v);
    }
    a
}

/// "13:56", Algeria time, from the server's or this device's moment.
pub fn clock(at: &str) -> String {
    if at.len() <= 5 {
        return at.to_string();
    }
    let ms = js_sys::Date::parse(at);
    if ms.is_nan() {
        return String::new();
    }
    moment(ms).1
}

/// The day and the time in Algeria, an hour ahead of UTC all year.
pub fn moment(ms: f64) -> (String, String) {
    let iso = js_sys::Date::new(&(ms + 3_600_000.0).into())
        .to_iso_string()
        .as_string()
        .unwrap_or_default();
    let part = |from: usize, to: usize| iso.get(from..to).unwrap_or_default().to_string();
    (part(0, 10), part(11, 16))
}

/// A session's place in the workshop; the first is 1.
pub fn number(door: &Door, session: &str) -> usize {
    door.sessions
        .iter()
        .position(|s| s.id == session)
        .map_or(1, |i| i + 1)
}

/// "Embedded Systems, session 1. 14 of 24 in".
pub fn head(lang: Lang, door: &Door, session: &str) -> String {
    let mut a = FluentArgs::new();
    a.set("name", door.name.clone());
    a.set("n", number(door, session) as u32);
    a.set("in", door.present(session) as u32);
    a.set("all", door.accepted() as u32);
    t(lang, "dr-head", Some(&a))
}

pub fn comma(lang: Lang) -> &'static str {
    if lang == Lang::Ar { "، " } else { ", " }
}

/// "Group B, Lab B12".
pub fn group_words(lang: Lang, door: &Door, id: &str, session: &str) -> Option<String> {
    let g = door.groups.iter().find(|g| g.id == id)?;
    let room = g.room.clone().or_else(|| {
        door.sessions
            .iter()
            .find(|s| s.id == session)
            .and_then(|s| s.room.clone())
    });
    let name = t(lang, "gr-group", Some(&args([("name", g.name.clone())])));
    Some(
        [Some(name), room]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(comma(lang)),
    )
}

/// "19 of 30", or "19" without a number of seats.
pub fn seats(lang: Lang, door: &Door, id: &str) -> String {
    let mut a = FluentArgs::new();
    a.set("n", door.in_group(id) as u32);
    match door
        .groups
        .iter()
        .find(|g| g.id == id)
        .and_then(|g| g.seats)
    {
        Some(s) => {
            a.set("seats", s);
            t(lang, "dr-of", Some(&a))
        }
        None => door.in_group(id).to_string(),
    }
}

/// Under someone's name: "@amina.bk. W-0142. Accepted, group A".
pub fn person_line(lang: Lang, door: &Door, p: &DoorPerson) -> String {
    let accepted = if p.accepted {
        let grp = p
            .grp
            .as_deref()
            .and_then(|g| door.groups.iter().find(|x| x.id == g))
            .map(|g| t(lang, "gr-group-in", Some(&args([("name", g.name.clone())]))));
        [Some(t(lang, "dr-accepted", None)), grp]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(comma(lang))
    } else {
        t(lang, "dr-not-accepted", None)
    };
    [
        p.username.as_ref().map(|u| format!("@{u}")),
        p.number.clone().filter(|_| p.accepted),
        Some(accepted),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .sentences()
}

/// The mark, the title and the line under the camera for what was just scanned.
pub fn result(
    lang: Lang,
    door: &Door,
    seen: &Seen,
    waits: usize,
    saved_at: Option<&str>,
    phone: bool,
) -> (Icon, String, Option<String>) {
    let w = |k: &str| t(lang, k, None);
    let a = &seen.answer;
    let name = a.name.clone().unwrap_or_default();
    let at = || a.at.as_deref().map(clock).unwrap_or_default();
    let group = |g: &Option<String>| {
        g.as_deref()
            .and_then(|g| door.groups.iter().find(|x| x.id == g))
            .map(|g| t(lang, "gr-group", Some(&args([("name", g.name.clone())]))))
    };
    if seen.not_listed {
        let line = match saved_at {
            Some(at) => t(lang, "dr-not-listed-at", Some(&args([("time", at.into())]))),
            None => w("dr-not-listed"),
        };
        return (Icon::Offline, w("dr-member"), Some(line));
    }
    match a.state {
        State::In if seen.waits => {
            let mut x = FluentArgs::new();
            x.set("n", waits.max(1) as u32);
            (
                Icon::Offline,
                name,
                Some(t(
                    lang,
                    if phone { "dr-saved" } else { "dr-saved-pc" },
                    Some(&x),
                )),
            )
        }
        State::In => {
            let said = t(lang, "dr-in", Some(&args([("time", at())])));
            let line: Vec<String> = [Some(said), group(&a.grp)].into_iter().flatten().collect();
            (Icon::Check, name, Some(line.sentences()))
        }
        State::Already => (
            Icon::Check,
            name,
            Some(t(lang, "dr-already", Some(&args([("time", at())])))),
        ),
        State::NotAccepted => {
            let place = a.waiting.map(|n| {
                let place = crate::screens::application_status::ordinal(lang, n);
                t(lang, "dr-place", Some(&args([("place", place)])))
            });
            let line: Vec<String> = [Some(w("dr-not-in-workshop")), place]
                .into_iter()
                .flatten()
                .collect();
            (Icon::Alert, name, Some(line.join(" ")))
        }
        State::OtherGroup => {
            let theirs = a
                .grp
                .as_deref()
                .and_then(|g| group_words(lang, door, g, ""))
                .unwrap_or_default();
            (
                Icon::Alert,
                name,
                Some(t(lang, "dr-other-group", Some(&args([("group", theirs)])))),
            )
        }
        State::Unknown => (Icon::Alert, w("dr-unknown"), Some(w("dr-unknown-body"))),
    }
}

/// "Tue 8 Dec".
pub fn day_words(lang: Lang, s: &DoorSession) -> Option<String> {
    s.day
        .as_deref()
        .and_then(Day::parse)
        .map(|d| d.short_with_weekday(lang))
}

/// The notes over a door page: what waits for a connection, and what isn't saved.
#[component]
pub fn Notes(look: Look, acts: Acts, offline: Signal<bool>) -> impl IntoView {
    let ui = expect_context::<Ui>();
    move || {
        let lang = ui.lang.get();
        let n = look.waits();
        if n == 0 {
            return None;
        }
        let mut a = FluentArgs::new();
        a.set("n", n as u32);
        Some(match look.failed.get() {
            Some(code) if !offline.get() => {
                a.set("code", code);
                view! {
                    <div class="form-message form-message-error dr-note t-label-regular" role="alert">
                        <IconView icon=Icon::Alert size=18 />
                        <span>{t(lang, "dr-not-sent", Some(&a))}</span>
                        <Button label=t(lang, "me-retry", None) kind=ButtonKind::Quiet on_click=acts.on_send />
                    </div>
                }
                .into_any()
            }
            _ => view! {
                <p class="form-message t-label-regular" role="status">
                    <IconView icon=Icon::Offline size=18 />
                    <span>{t(lang, "dr-to-sync", Some(&a))}</span>
                </p>
            }
            .into_any(),
        })
    }
}

/// The page's name, with Back: on a phone in a bar of its own.
#[component]
pub fn Head(
    #[prop(into)] title: Signal<String>,
    on_back: Callback<()>,
    phone: bool,
    #[prop(optional)] end: Option<Children>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let back = move || {
        view! { <IconButton icon=Icon::Back label=Signal::derive(move || t(ui.lang.get(), "go-back", None)) on_click=on_back /> }
    };
    view! {
        {phone.then(|| view! { <nav class="auth-nav give-nav">{back()}</nav> })}
        <div class="wm-head">
            {(!phone).then(back)}
            <h1 class="t-large-title" dir="auto">{title}</h1>
            {end.map(|e| e())}
        </div>
    }
}

/// Check-in, in Manage: the workshops this person checks people in to.
#[component]
pub fn DoorList(
    #[prop(into)] state: Signal<Load<Vec<DoorWorkshop>>>,
    /// Today, "2026-12-08".
    #[prop(into)]
    today: Signal<String>,
    on_open: Callback<String>,
    on_retry: Callback<()>,
    /// Phone: back to Manage.
    #[prop(optional_no_strip)]
    on_back: Option<Callback<()>>,
    phone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let title = Signal::derive(move || t(ui.lang.get(), "tool-checkin", None));
    let line = move |lang: Lang, w: &DoorWorkshop| {
        let day = Day::parse(&w.day);
        let now = Day::parse(&today.get());
        let day = match (day, now) {
            (Some(d), Some(n)) if d == n => t(lang, "dr-today", None),
            (Some(d), Some(n)) if d == n.add_days(1) => t(lang, "dr-tomorrow", None),
            (Some(d), _) => d.short_with_weekday(lang),
            _ => String::new(),
        };
        [
            Some(t(lang, "dr-session", Some(&args([("n", w.n.to_string())])))),
            Some(day),
            w.starts.clone(),
            w.room.clone(),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(comma(lang))
    };
    let body = move || {
        let lang = ui.lang.get();
        match state.get() {
            Load::Loading => view! {
                <div class="wm-loading">{(0..4).map(|_| view! { <SkeletonRow /> }).collect_view()}</div>
            }
            .into_any(),
            Load::Error(code) => not_loaded(lang, "dr-list-error", code, on_retry),
            Load::Ready(all) if all.is_empty() => view! {
                <StateBlock icon=Icon::Qr title=t(lang, "dr-list-none", None) body=t(lang, "dr-list-none-body", None) />
            }
            .into_any(),
            Load::Ready(all) => view! {
                <ListCard>
                    {all.into_iter().map(|w| {
                        let id = w.id.clone();
                        view! {
                            <ListRow title=w.name.clone() caption=line(lang, &w) end=RowEnd::Chevron
                                on_click=Callback::new(move |()| on_open.run(id.clone())) />
                        }
                    }).collect_view()}
                </ListCard>
            }
            .into_any(),
        }
    };
    view! {
        <div class="wm mw" class:wm-phone=phone>
            {match on_back {
                Some(b) if phone => view! { <Head title=title on_back=b phone=true /> }.into_any(),
                _ => view! { <div class="wm-head"><h1 class="t-large-title">{title}</h1></div> }.into_any(),
            }}
            {body}
        </div>
    }
}

#[cfg(debug_assertions)]
pub mod sample {
    //! Figma's Embedded Systems at the door (79:770, 79:995, 79:1065).
    use super::*;
    use wameedh_supa::door::{DoorGroup, Mark};

    pub fn door(lang: Lang) -> Door {
        let ar = lang == Lang::Ar;
        let person = |id: &str, en: &str, name: &str, user: &str, n: &str, grp: &str| DoorPerson {
            id: id.into(),
            name: if ar { name } else { en }.into(),
            username: Some(user.into()),
            number: Some(n.into()),
            accepted: true,
            grp: Some(grp.into()),
            key: None,
        };
        let mut people = vec![
            person(
                "p1",
                "Amina Belkacem",
                "أمينة بلقاسم",
                "amina.bk",
                "W-0142",
                "a",
            ),
            person(
                "p2",
                "Karim Ait Ali",
                "كريم آيت علي",
                "karim.aa",
                "W-0087",
                "a",
            ),
            person("p3", "Mahdi Haddad", "مهدي حداد", "mahdi.h", "W-0103", "b"),
            person("p4", "Nour Hamidi", "نور حميدي", "nour.h", "W-0120", "b"),
            person(
                "p5",
                "Rayan Boudiaf",
                "ريان بوضياف",
                "rayan.b",
                "W-0131",
                "a",
            ),
        ];
        let mark = |person: &str, status: &str, at: Option<&str>, reason: Option<&str>| Mark {
            session: "s1".into(),
            person: person.into(),
            status: status.into(),
            at: at.map(Into::into),
            reason: reason.map(Into::into),
            ..Mark::default()
        };
        let mut attendance = vec![
            mark("p1", "present", Some("13:56"), None),
            mark("p2", "absent", None, None),
            mark(
                "p3",
                "justified",
                None,
                Some(if ar {
                    "تأجيل امتحان"
                } else {
                    "exam rescheduled"
                }),
            ),
            mark("p4", "present", Some("14:02"), None),
            mark("p5", "present", Some("13:41"), None),
        ];
        // The rest of the 24, whom Figma's five rows stand for.
        for i in 6..=24 {
            let id = format!("p{i}");
            people.push(DoorPerson {
                id: id.clone(),
                name: format!("{} {i}", if ar { "ياسمين" } else { "Yasmine" }),
                username: Some(format!("yasmine.{i}")),
                number: Some(format!("W-02{i:02}")),
                accepted: true,
                grp: Some("b".into()),
                key: None,
            });
            attendance.push(if i == 24 {
                mark(&id, "absent", None, None)
            } else {
                mark(&id, "present", Some("14:05"), None)
            });
        }
        let session = |id: &str, day: &str| DoorSession {
            id: id.into(),
            day: Some(day.into()),
            starts: Some("14:00".into()),
            ends: Some("16:00".into()),
            room: Some("A103".into()),
            title: None,
        };
        Door {
            id: "embedded".into(),
            name: if ar {
                "الأنظمة المدمجة"
            } else {
                "Embedded Systems"
            }
            .into(),
            may_edit: true,
            today: "2026-12-08".into(),
            sessions: vec![
                session("s1", "2026-12-08"),
                session("s2", "2026-12-15"),
                session("s3", "2026-12-22"),
            ],
            groups: vec![
                DoorGroup {
                    id: "a".into(),
                    name: if ar { "أ" } else { "A" }.into(),
                    room: Some("A103".into()),
                    seats: Some(12),
                },
                DoorGroup {
                    id: "b".into(),
                    name: if ar { "ب" } else { "B" }.into(),
                    room: Some("Lab B12".into()),
                    seats: Some(30),
                },
            ],
            people,
            attendance,
        }
    }

    pub fn acts() -> Acts {
        let nothing = Callback::new(|()| ());
        Acts {
            on_code: Callback::new(|_| ()),
            on_entry: Callback::new(|_| ()),
            on_number: Callback::new(|_| ()),
            on_mark: Callback::new(|_| ()),
            on_view: Callback::new(|_| ()),
            on_send: nothing,
            on_retry: nothing,
            on_back: nothing,
        }
    }

    /// The page in the app's own frame on PC.
    pub fn framed(
        selected: &'static str,
        page: impl Fn(bool) -> AnyView + Send + 'static,
    ) -> impl IntoView {
        use crate::screens::shell::{PcShell, Tool, use_pc};
        let pc = use_pc();
        move || {
            let phone = !pc.get();
            let page = page(phone);
            if phone {
                return page;
            }
            view! {
                <PcShell expanded=RwSignal::new(true)
                    tools=Signal::stored(vec![Tool::WorkshopManagement, Tool::CheckIn])
                    selected=RwSignal::new(selected)>{page}</PcShell>
            }
            .into_any()
        }
    }
}

/// `#door-{list,none,loading,error}`: Check-in in Manage.
#[cfg(debug_assertions)]
#[component]
pub fn DoorListPreview(state: String) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let now = Signal::derive(move || {
        let ar = ui.lang.get() == Lang::Ar;
        let one = |id: &str, en: &str, name: &str, day: &str, n: u32, room: &str| DoorWorkshop {
            id: id.into(),
            name: if ar { name } else { en }.into(),
            day: day.into(),
            starts: Some("14:00".into()),
            room: Some(room.into()),
            n,
        };
        match state.as_str() {
            "loading" => Load::Loading,
            "error" => Load::Error("D-503".into()),
            "none" => Load::Ready(Vec::new()),
            _ => Load::Ready(vec![
                one(
                    "e",
                    "Embedded Systems",
                    "الأنظمة المدمجة",
                    "2026-12-08",
                    1,
                    "A103",
                ),
                one(
                    "p",
                    "PCB Design",
                    "تصميم الدارات المطبوعة",
                    "2026-12-09",
                    2,
                    "Lab B12",
                ),
                one("s", "Soldering", "اللحام", "2026-12-14", 1, "Lab B12"),
            ]),
        }
    });
    sample::framed("checkin", move |phone| {
        view! {
            <DoorList state=now today=Signal::stored("2026-12-08".to_string()) phone=phone
                on_open=Callback::new(|_| ()) on_retry=Callback::new(|()| ())
                on_back=Some(Callback::new(|()| ())) />
        }
        .into_any()
    })
}

#[cfg(all(test, debug_assertions))]
mod tests {
    use super::*;

    fn said(lang: Lang, a: Answer, waits: bool) -> (String, String) {
        let d = sample::door(lang);
        let seen = Seen {
            answer: a,
            waits,
            ..Seen::default()
        };
        let (_, title, line) = result(lang, &d, &seen, 3, None, true);
        let plain = |s: String| s.replace(['\u{2068}', '\u{2069}'], "");
        (plain(title), plain(line.unwrap_or_default()))
    }

    fn amina(state: State) -> Answer {
        Answer {
            state,
            name: Some("Amina Belkacem".into()),
            at: Some("13:56".into()),
            grp: Some("a".into()),
            ..Answer::default()
        }
    }

    #[test]
    fn the_results_say_what_figma_says() {
        let en = |a, w| said(Lang::En, a, w).1;
        assert_eq!(en(amina(State::In), false), "Checked in, 13:56. Group A");
        assert_eq!(
            en(amina(State::Already), false),
            "Already checked in at 13:56"
        );
        assert_eq!(
            en(amina(State::In), true),
            "Saved on this phone. 3 check-ins waiting to send."
        );
        let third = Answer {
            waiting: Some(3),
            ..amina(State::NotAccepted)
        };
        assert_eq!(
            en(third, false),
            "Not accepted to this workshop. They’re 3rd on the waiting list."
        );
        assert_eq!(
            en(amina(State::OtherGroup), false),
            "In Group A, A103, not this one."
        );
        assert_eq!(
            said(Lang::En, Answer::default(), false),
            (
                "Not a Wameedh member QR".into(),
                "Error Q-\u{2060}400".into()
            )
        );
    }

    #[test]
    fn the_head_counts_who_is_in() {
        let d = sample::door(Lang::En);
        let plain = |s: String| s.replace(['\u{2068}', '\u{2069}'], "");
        assert_eq!(
            plain(head(Lang::En, &d, "s1")),
            "Embedded Systems, session 1. 21 of 24 in"
        );
        assert_eq!(
            plain(person_line(Lang::En, &d, &d.people[0])),
            "@amina.bk. W-0142. Accepted, group A"
        );
        assert_eq!(plain(seats(Lang::En, &d, "a")), "3 of 12");
    }
}
