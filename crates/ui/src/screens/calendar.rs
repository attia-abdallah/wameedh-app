//! P6.24 The club's calendar (Figma 411:98421; PC 411:98805): the coming days down the copper
//! trace, today's via filled. Everything, or what the reader is in, invited to or has to do.
//! What takes a page opens it; on PC it stands beside the list first.

use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::calendar::{Calendar as Page, Item, Kind};
use wameedh_supa::meetings::Page as MeetingPage;

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, IconButton, ListCard, ListRow, RichRead, RowEnd};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::pdf;
use crate::screens::contacts::not_loaded;
use crate::screens::meeting_form::invited_line;
use crate::screens::people::title_name;
use crate::screens::task_words::{listed, say, sentences};
use crate::shared::kept::said_when;
use crate::shared::load::Load;

pub type CalendarState = Load<Page>;

#[derive(Clone, Copy)]
pub struct Look {
    pub mine: RwSignal<bool>,
    /// What stands beside the list, on PC.
    pub item: RwSignal<Option<String>>,
}

impl Look {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self {
            mine: RwSignal::new(false),
            item: RwSignal::new(None),
        }
    }

    pub fn clear(&self) {
        self.mine.set(false);
        self.item.set(None);
    }
}

#[derive(Clone, Copy)]
pub struct CalendarActs {
    pub back: Callback<()>,
    pub retry: Callback<()>,
    /// Its own page.
    pub open: Callback<Item>,
    /// The coming weeks as they show, as a PDF.
    pub pdf: Callback<()>,
    pub retry_meeting: Callback<()>,
}

/// One via of the trace: a day, or the days something lasts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stop {
    pub day: String,
    /// For what lasts and hasn't begun.
    pub until: Option<String>,
    pub items: Vec<Item>,
}

/// The list, a stop for each day that has something.
pub fn stops(page: &Page, mine: bool) -> Vec<Stop> {
    let mut all: Vec<Stop> = Vec::new();
    for i in page.items.iter().filter(|i| !mine || i.mine) {
        let until = i.ends_day.clone().filter(|_| i.day > page.today);
        match all
            .iter_mut()
            .rev()
            .find(|s| s.day == i.day && s.until == until)
        {
            Some(s) => s.items.push(i.clone()),
            None => all.push(Stop {
                day: i.day.clone(),
                until,
                items: vec![i.clone()],
            }),
        }
    }
    // A day before the weeks that start on it, whatever had no hour.
    all.sort_by(|a, b| (&a.day, &a.until).cmp(&(&b.day, &b.until)));
    all
}

/// "Sun 14 Dec".
fn whole(lang: Lang, day: &str) -> String {
    Day::parse(day).map_or_else(String::new, |d| d.short_with_weekday(lang))
}

/// "Mon 15" while the month is today's, "Mon 4 Jan" after.
fn near(lang: Lang, day: &str, today: &str) -> String {
    let said = whole(lang, day);
    if day.get(..7) != today.get(..7) {
        return said;
    }
    said.rsplit_once(' ')
        .map_or(said.clone(), |(d, _)| d.to_string())
}

/// "lun. 15" heads a line as "Lun. 15".
fn first_up(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map(|f| f.to_uppercase().chain(c).collect())
        .unwrap_or_default()
}

pub fn head(lang: Lang, s: &Stop, today: &str) -> String {
    let said = match &s.until {
        _ if s.day == today => say(lang, "cal-today", [("day", whole(lang, today))]),
        Some(until) => {
            // "Sat 20 to Sat 3 Jan": the month once, unless they say two different ones.
            let from = near(lang, &s.day, today);
            say(
                lang,
                "cal-from-to",
                [("from", from), ("to", whole(lang, until))],
            )
        }
        None => near(lang, &s.day, today),
    };
    first_up(&said)
}

/// "Embedded Systems, session 1", "Exams until Thu 15 Jan".
pub fn named(lang: Lang, i: &Item, today: &str) -> String {
    let title = match (&i.kind, i.number) {
        (Kind::Session, Some(n)) => say(
            lang,
            "cal-session",
            [
                ("name", i.name.clone().unwrap_or_default()),
                ("n", n.to_string()),
            ],
        ),
        (Kind::Session, None) => i.name.clone().unwrap_or_default(),
        _ => i.title.clone().unwrap_or_default(),
    };
    match &i.ends_day {
        // Its days head it when they haven't begun.
        Some(e) if i.day == today => say(
            lang,
            "cal-until",
            [("name", title), ("day", whole(lang, e))],
        ),
        _ => title,
    }
}

fn whose(lang: Lang, i: &Item) -> String {
    listed(
        lang,
        i.to.iter()
            .map(|x| title_name(lang, x.builtin.as_deref(), &x.name)),
    )
}

/// What the reader has to do with it; nothing among their own, where it goes without saying.
fn standing(lang: Lang, i: &Item) -> Option<String> {
    let key = match i.kind {
        Kind::Session if i.gives => "cal-you-give",
        Kind::Session => "cal-you-in",
        Kind::Meeting => "cal-you-invited",
        Kind::Period => return None,
        _ => "cal-your-task",
    };
    i.mine.then(|| t(lang, key, None))
}

/// The line under it.
pub fn under(lang: Lang, i: &Item, mine: bool) -> String {
    let said = |parts: [Option<String>; 2]| {
        sentences(parts.into_iter().flatten().filter(|s| !s.is_empty()))
    };
    match i.kind {
        Kind::Session | Kind::Meeting => {
            said([i.place.clone(), standing(lang, i).filter(|_| !mine)])
        }
        Kind::Task => standing(lang, i).unwrap_or_else(|| whose(lang, i)),
        Kind::ProjectTask | Kind::WorkshopTask => said([i.name.clone(), standing(lang, i)]),
        Kind::Period => said([
            Some(t(lang, "cal-university", None)),
            match (i.paused, i.about) {
                (true, _) => Some(t(lang, "cal-paused", None)),
                (_, true) => Some(t(lang, "cal-may-move", None)),
                _ => None,
            },
        ]),
    }
}

/// The coming weeks on paper, as the page shows them.
pub fn table(lang: Lang, page: &Page, mine: bool) -> pdf::Table {
    let tr = |k: &str| t(lang, k, None);
    let rows = stops(page, mine)
        .iter()
        .flat_map(|s| {
            let day = head(lang, s, &page.today);
            s.items.iter().enumerate().map(move |(k, i)| {
                vec![
                    if k == 0 { day.clone() } else { String::new() },
                    i.time.clone().unwrap_or_default(),
                    named(lang, i, &page.today),
                    under(lang, i, mine),
                ]
            })
        })
        .collect();
    pdf::Table {
        title: tr("cal-title"),
        line: if mine { tr("cal-mine") } else { String::new() },
        heads: vec![
            (tr("cal-col-day"), 1.3),
            (tr("cal-col-time"), 0.6),
            (tr("cal-col-what"), 2.6),
            (tr("cal-col-where"), 2.4),
        ],
        rows,
        rtl: lang == Lang::Ar,
        looks: vec![
            pdf::Look::Plain,
            pdf::Look::Code,
            pdf::Look::Name,
            pdf::Look::Plain,
        ],
        ..pdf::Table::default()
    }
}

#[component]
pub fn Calendar(
    #[prop(into)] state: Signal<CalendarState>,
    /// When the copy that shows was read, when it isn't from now.
    #[prop(into)]
    loaded_at: Signal<Option<String>>,
    look: Look,
    /// The meeting beside the list, read whole.
    #[prop(into)]
    meeting: Signal<Load<MeetingPage>>,
    #[prop(into)] offline: Signal<bool>,
    acts: CalendarActs,
    phone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let page = Memo::new(move |_| {
        state.with(|s| match s {
            Load::Ready(p) => p.clone(),
            _ => Page::default(),
        })
    });
    let item = move |lang: Lang, i: Item, today: &str, mine: bool| {
        let (title, line) = (named(lang, &i, today), under(lang, &i, mine));
        let time = i.time.clone().unwrap_or_default();
        let words = view! {
            <span class="t-label-regular mono cal-time" dir="ltr">{time}</span>
            <span class="cal-words">
                <span class="t-body" dir="auto">{title}</span>
                {(!line.is_empty()).then(|| view! { <span class="t-caption" dir="auto">{line}</span> })}
            </span>
        };
        // The university's days have no page; on PC what is known of them stands beside.
        if phone && i.kind == Kind::Period {
            return view! { <div class="cal-item">{words}</div> }.into_any();
        }
        let id = i.id.clone();
        let on =
            move || (!phone).then(|| look.item.with(|x| x.as_deref() == Some(&id)).to_string());
        view! {
            <button type="button" class="cal-item" aria-pressed=on on:click=move |_| {
                if phone { acts.open.run(i.clone()) } else { look.item.set(Some(i.id.clone())) }
            }>{words}</button>
        }
        .into_any()
    };
    let list = move || {
        let lang = ui.lang.get();
        match state.get() {
            Load::Loading => view! {
                <div class="cal-waits" role="status" aria-label=tr("clb-loading")>
                    {(0..6).map(|_| view! { <span class="sk"></span> }).collect_view()}
                </div>
            }
            .into_any(),
            Load::Error(code) => not_loaded(lang, "cal-not-loaded", code, acts.retry),
            Load::Ready(p) => {
                let mine = look.mine.get();
                let all = stops(&p, mine);
                let n = all.len();
                let quiet = match mine {
                    true if !p.items.iter().any(|i| i.mine && i.kind != Kind::Period) => {
                        Some("cal-none-mine")
                    }
                    false if p.items.is_empty() => Some("cal-none"),
                    _ => None,
                };
                let days = all
                    .into_iter()
                    .enumerate()
                    .map(|(k, s)| {
                        let title = head(lang, &s, &p.today);
                        let open = s.day != p.today;
                        let items = s
                            .items
                            .into_iter()
                            .map(|i| item(lang, i, &p.today, mine))
                            .collect_view();
                        view! {
                            <li class="cal-day">
                                <span class="handover-via" class:handover-via-open=open></span>
                                {(k + 1 < n).then(|| view! { <span class="handover-trace"></span> })}
                                <h2 class="t-headline">{title}</h2>
                                {items}
                            </li>
                        }
                    })
                    .collect_view();
                view! {
                    {quiet.map(|k| view! { <p class="t-body cal-quiet" role="status">{t(lang, k, None)}</p> })}
                    <ol class="cal-days">{days}</ol>
                }
                .into_any()
            }
        }
    };
    let ready = move || state.with(|s| matches!(s, Load::Ready(_)));
    let orders = move || {
        ready().then(|| {
            let order = move |mine: bool, k: &'static str| {
                view! {
                    <button type="button" class="pj-segment t-label" aria-pressed=move || (look.mine.get() == mine).to_string()
                        on:click=move |_| look.mine.set(mine)>{tr(k)}</button>
                }
            };
            view! {
                <div class="pj-segments" role="group" aria-label=tr("cal-title")>
                    {order(false, "cal-everything")}
                    {order(true, "cal-mine")}
                </div>
            }
        })
    };
    let old = move || {
        let lang = ui.lang.get();
        let at = loaded_at.get();
        (offline.get() || at.is_some()).then(|| {
            let text = match at.map(|at| said_when(lang, &at)).filter(|w| !w.is_empty()) {
                Some(when) => say(lang, "cal-offline", [("when", when)]),
                None => t(lang, "offline-web", None),
            };
            view! {
                <p class="offline-message t-label-regular" role="status"><IconView icon=Icon::Offline size=18 /><span>{text}</span></p>
            }
        })
    };
    if phone {
        return view! {
            <div class="pj-page cal" role="region" aria-label=tr("cal-title")>
                <nav class="cb-nav cb-nav-phone"><IconButton icon=Icon::Back label=tr("go-back") on_click=acts.back /></nav>
                <h1 class="t-large-title">{tr("cal-title")}</h1>
                {old}
                {orders}
                {list}
            </div>
        }
        .into_any();
    }
    let chosen = Memo::new(move |_| {
        let id = look.item.get()?;
        page.with(|p| p.items.iter().find(|i| i.id == id).cloned())
    });
    let pane = move || {
        let i = chosen.get()?;
        let today = page.with(|p| p.today.clone());
        Some(beside(ui.lang.get(), &i, &today, meeting, acts))
    };
    view! {
        <div class="pj pc-main pj-pc">
            <section class="pj-hub cal-list cal" aria-label=tr("cal-title")>
                <header class="cal-top">
                    <h1 class="t-title">{tr("cal-title")}</h1>
                    {orders}
                    {move || (ready() && page.with(|p| !p.items.is_empty())).then(|| view! {
                        <Button label=tr("cal-pdf") kind=ButtonKind::Secondary on_click=acts.pdf />
                    })}
                </header>
                {old}
                {list}
            </section>
            <section class="pj-content" aria-live="polite">{pane}</section>
        </div>
    }
    .into_any()
}

/// PC: one of them beside the list (411:98805), with the way to its own page.
fn beside(
    lang: Lang,
    i: &Item,
    today: &str,
    meeting: Signal<Load<MeetingPage>>,
    acts: CalendarActs,
) -> impl IntoView + use<> {
    let of = StoredValue::new(i.clone());
    let go = Callback::new(move |()| acts.open.run(of.get_value()));
    let day = whole(lang, i.began.as_deref().unwrap_or(&i.day));
    let when = match (&i.ends_day, &i.time) {
        (Some(e), _) => say(lang, "cal-from-to", [("from", day), ("to", whole(lang, e))]),
        (None, Some(time)) => listed(lang, [day, time.clone()]),
        _ => day,
    };
    let when = first_up(&when);
    let place = i.place.clone().unwrap_or_default();
    let name = match i.kind {
        Kind::Period => i.title.clone().unwrap_or_default(),
        // Its days are in the card.
        _ => named(
            lang,
            &Item {
                ends_day: None,
                ..i.clone()
            },
            today,
        ),
    };
    let more = match i.kind {
        // The session's own name, and what the reader is in it.
        Kind::Session => [i.title.clone(), standing(lang, i)],
        Kind::Meeting => [None, None],
        Kind::Task => [Some(whose(lang, i)), standing(lang, i)],
        Kind::ProjectTask | Kind::WorkshopTask => [i.name.clone(), standing(lang, i)],
        Kind::Period => [Some(under(lang, i, true)), None],
    };
    let more = more
        .into_iter()
        .flatten()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>();
    let button = match i.kind {
        Kind::Session => Some("cal-open-workshop"),
        Kind::Meeting => Some("cal-open-meeting"),
        Kind::Period => None,
        _ => Some("cal-open-task"),
    };
    let is_meeting = i.kind == Kind::Meeting;
    let id = i.id.clone();
    let read = move || {
        if !is_meeting {
            return None;
        }
        Some(match meeting.get() {
            Load::Ready(p) if p.row.id == id => {
                let to = invited_line(lang, &p.to);
                view! {
                    {(!to.is_empty()).then(|| view! {
                        <ListCard><ListRow title=t(lang, "mee-invited", None) caption=to end=RowEnd::Chevron on_click=go /></ListCard>
                    })}
                    {(!p.programme.is_empty()).then(|| view! {
                        <h3 class="t-headline">{t(lang, "mee-programme", None)}</h3>
                        <RichRead blocks=p.programme.clone() files=None />
                    })}
                }
                .into_any()
            }
            Load::Error(code) => not_loaded(lang, "cal-meeting-not-loaded", code, acts.retry_meeting),
            _ => view! { <span class="sk mbr-sk-line" role="status" aria-label=t(lang, "clb-loading", None)></span> }.into_any(),
        })
    };
    let first = match button {
        Some(_) => view! { <ListRow title=when caption=place end=RowEnd::Chevron on_click=go /> }
            .into_any(),
        None => {
            view! { <div class="mbr-field"><span class="t-body">{when}</span></div> }.into_any()
        }
    };
    view! {
        <div class="mbr-pane cal-pane">
            <h2 class="t-title" dir="auto">{name}</h2>
            <div class="list-card">
                {first}
                {more.into_iter().map(|s| view! { <div class="mbr-field"><span class="t-body" dir="auto">{s}</span></div> }).collect_view()}
            </div>
            {read}
            {button.map(|k| view! { <div><Button label=t(lang, k, None) kind=ButtonKind::Secondary on_click=go /></div> })}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page() -> Page {
        serde_json::from_value(serde_json::json!({
            "today": "2026-12-14", "last": "2027-02-07",
            "items": [
                { "kind": "period", "id": "p0", "day": "2026-12-14", "began": "2026-12-10", "ends_day": "2026-12-17", "title": "Tests", "mine": true, "paused": true },
                { "kind": "session", "id": "s1", "day": "2026-12-14", "time": "10:00", "name": "Embedded Systems", "number": 1, "place": "B12", "mine": true },
                { "kind": "period", "id": "p1", "day": "2026-12-20", "ends_day": "2027-01-03", "title": "Winter holidays", "mine": true },
                { "kind": "meeting", "id": "m1", "day": "2026-12-20", "time": "18:00", "title": "Board meeting", "place": "Club room" },
                { "kind": "task", "id": "t1", "day": "2027-01-04", "time": "23:59", "title": "Video", "to": [{ "title": "x", "name": "Media team", "builtin": "media_team" }, { "id": "u", "name": "Nour Hamidi" }] }
            ]
        }))
        .unwrap()
    }

    fn plain(s: String) -> String {
        s.replace(['\u{2066}', '\u{2068}', '\u{2069}'], "")
    }

    #[test]
    fn a_stop_for_each_day() {
        let p = page();
        let all = stops(&p, false);
        let heads: Vec<String> = all
            .iter()
            .map(|s| plain(head(Lang::En, s, &p.today)))
            .collect();
        assert_eq!(
            heads,
            [
                "Today, Mon 14 Dec",
                "Sun 20",
                "Sun 20 to Sun 3 Jan",
                "Mon 4 Jan"
            ]
        );
        assert_eq!(all[0].items.len(), 2);
        // Lowercase in French, but not at the start of a line.
        assert_eq!(plain(head(Lang::Fr, &all[1], &p.today)), "Dim. 20");
        // Only theirs: the meeting and the task go, the holidays stay.
        assert_eq!(stops(&p, true).len(), 2);
    }

    #[test]
    fn what_each_one_says() {
        let p = page();
        let name = |k: usize| plain(named(Lang::En, &p.items[k], &p.today));
        let line = |k: usize, mine| plain(under(Lang::En, &p.items[k], mine));
        assert_eq!(name(0), "Tests until Thu 17 Dec");
        assert_eq!(line(0, false), "University. The club pauses workshops");
        assert_eq!(name(1), "Embedded Systems, session 1");
        assert_eq!(line(1, false), "B12. You’re in it");
        assert_eq!(line(1, true), "B12");
        // It hasn't begun: its days are its heading.
        assert_eq!(name(2), "Winter holidays");
        assert_eq!(line(4, false), "Media team, Nour Hamidi");
    }

    #[test]
    fn on_paper_a_day_is_said_once() {
        let made = table(Lang::En, &page(), false);
        assert_eq!(made.rows.len(), 5);
        assert!(made.rows.iter().all(|r| r.len() == made.heads.len()));
        assert!(!made.rows[0][0].is_empty() && made.rows[1][0].is_empty());
    }
}
