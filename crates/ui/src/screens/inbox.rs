//! P2.14 Inbox (phone 80:1172, PC 80:1299): what the app and the club left for someone,
//! newest first. An unread note is bold with a dot. On PC the note opens beside the list;
//! on a phone it opens as it arrives (P0.46), with the way to what it is about.

use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::inbox::{Inbox, Note};
pub use wameedh_words::note::Opens;
use wameedh_words::note::{Said, args, comma, plain, said, short};

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, IconButton, SkeletonRow, StateBlock};
use crate::i18n::{Sentences, t};
use crate::icons::{Icon, IconView};
use crate::screens::contacts::{capital, not_loaded};
use crate::screens::notify::{NoteView, Pieces};
use crate::shared::load::Load;

pub type InboxState = Load<Inbox>;

/// In the list: "Today, 09:12", "Yesterday", "Mon 7 Dec, 18:00", "28 Nov". `whole` is the
/// open note's, always with its time.
pub fn when(lang: Lang, n: &Note, today: Day, whole: bool) -> String {
    let Some(d) = Day::parse(&n.day) else {
        return String::new();
    };
    let sep = comma(lang);
    let ago = today.days_since(d);
    let day = match ago {
        0 => t(lang, "mg-today", None),
        1 => t(lang, "inbox-yesterday", None),
        _ if d.year != today.year && (whole || ago > 6) => d.format(lang),
        _ if whole || (2..=6).contains(&ago) => d.short_with_weekday(lang),
        _ => {
            let full = d.format(lang);
            full.strip_suffix(&format!(" {}", d.year))
                .unwrap_or(&full)
                .to_string()
        }
    };
    if whole || ago == 0 || (2..=6).contains(&ago) {
        capital(&format!("{day}{sep}{}", n.time))
    } else {
        capital(&day)
    }
}

/// Under a note's title: what it says, or who it is from, then when.
fn caption(lang: Lang, n: &Note, s: &Said, today: Day) -> String {
    let says = plain(&s.body);
    let first = if s.row != s.title {
        // Its row says it already.
        None
    } else if says.is_empty() {
        s.from.clone().map(|who| from_line(lang, who))
    } else {
        Some(short(&says, 90))
    };
    let at = when(lang, n, today, false);
    match first {
        Some(f) => {
            let end = f.ends_with(['.', '!', '?', '؟', '…']);
            format!("{f}{} {at}", if end { "" } else { "." })
        }
        None => at,
    }
}

fn from_line(lang: Lang, name: String) -> String {
    t(lang, "inbox-from", Some(&args([("name", name)])))
}

fn opens_label(lang: Lang, o: &Opens) -> String {
    let key = match o {
        Opens::Status(_) => "inbox-open-status",
        Opens::Answer { .. } => "inbox-open-answer",
        Opens::Task { .. } => "inbox-open-task",
        Opens::Team { .. } => "inbox-open-team",
        Opens::Certificate(_) => "inbox-open-certificate",
        Opens::Ticket(_) => "inbox-open-ticket",
        Opens::Meeting(_) => "inbox-open-meeting",
        Opens::Project(_) | Opens::ProjectSpace(_) => "inbox-open-project",
        Opens::ProjectRequests => "inbox-open-requests",
        Opens::Badges => "inbox-open-badges",
        Opens::Pictures => "inbox-open-pictures",
        Opens::Recap(_) => "inbox-open-recap",
        _ => "inbox-open-workshop",
    };
    t(lang, key, None)
}

/// What the page asks for; its section answers.
#[derive(Clone, Copy)]
pub struct Acts {
    pub pick: Callback<String>,
    /// Back to the list on a phone.
    pub close: Callback<()>,
    /// Out of Inbox, on a phone.
    pub leave: Callback<()>,
    pub opens: Callback<Opens>,
    pub older: Callback<()>,
    pub retry: Callback<()>,
    pub log_in: Callback<()>,
}

/// The older notes asked for: on their way, or the code of what went wrong.
#[derive(Clone, Copy)]
pub struct Older {
    pub going: RwSignal<bool>,
    pub failed: RwSignal<Option<String>>,
}

#[component]
pub fn InboxScreen(
    #[prop(into)] state: Signal<InboxState>,
    phone: bool,
    #[prop(into)] signed_in: Signal<bool>,
    #[prop(into)] offline: Signal<bool>,
    #[prop(into)] loaded_at: Signal<Option<String>>,
    /// The note open.
    #[prop(into)]
    open: Signal<Option<String>>,
    /// The one opened just now, unread until then: its dot stays while it is open.
    #[prop(into)]
    fresh: Signal<Option<String>>,
    older: Older,
    acts: Acts,
    today: Day,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let ready = Memo::new(move |_| {
        state.with(|s| match s {
            Load::Ready(i) => Some(i.clone()),
            _ => None,
        })
    });
    let shown = Memo::new(move |_| {
        let id = open.get()?;
        ready.with(|i| i.as_ref()?.notes.iter().find(|n| n.id == id).cloned())
    });

    let row = move |n: Note| {
        let lang = ui.lang.get();
        let s = said(lang, &n);
        let under = caption(lang, &n, &s, today);
        let id = StoredValue::new(n.id.clone());
        let name = StoredValue::new(format!("{}{}{under}", s.row, comma(lang)));
        let unread = Signal::derive(move || {
            !n.read || fresh.with(|f| f.as_deref() == Some(id.read_value().as_str()))
        });
        let on = move || !phone && open.with(|o| o.as_deref() == Some(id.read_value().as_str()));
        view! {
            <li>
                <button type="button" class="ib-row" class:ib-on=on class:ib-unread=move || unread.get()
                    aria-label=move || unread.get().then(|| {
                        t(ui.lang.get(), "inbox-unread", Some(&args([("note", name.get_value())])))
                    })
                    aria-current=move || on().then_some("true")
                    on:click=move |_| acts.pick.run(id.get_value())>
                    <span class="ib-dot" aria-hidden="true"></span>
                    <span class="ib-text">
                        <span class="ib-title t-body"><bdi>{s.row}</bdi></span>
                        <span class="ib-line t-label-regular"><bdi>{under}</bdi></span>
                    </span>
                </button>
            </li>
        }
    };
    let foot = move || {
        ready.with(|i| i.as_ref().is_some_and(|i| i.older)).then(|| {
            view! {
                <div class="ib-foot">
                    {move || older.failed.get().map(|code| view! {
                        <p class="form-message form-message-error t-label-regular" role="alert">
                            {move || t(ui.lang.get(), "inbox-older-error", Some(&args([("code", code.clone())])))}
                        </p>
                    })}
                    <Button label=tr("inbox-older") kind=ButtonKind::Quiet busy=older.going disabled=offline
                        on_click=acts.older />
                </div>
            }
        })
    };
    let list = move || {
        if !signed_in.get() {
            return view! {
                <StateBlock icon=Icon::Inbox title=tr("inbox-log-in") body=tr("inbox-empty-body")
                    action=Box::new(move || view! { <Button label=tr("login-title") on_click=acts.log_in /> }.into_any()) />
            }
            .into_any();
        }
        match state.with(|s| match s {
            Load::Loading => Err(None),
            Load::Error(code) => Err(Some(code.clone())),
            Load::Ready(_) => Ok(()),
        }) {
            Err(None) => view! {
                <div class="ib-loading" role="status" aria-label=tr("inbox-loading")>
                    {(0..if phone { 7 } else { 8 }).map(|_| view! { <SkeletonRow /> }).collect_view()}
                </div>
            }
            .into_any(),
            Err(Some(code)) => not_loaded(ui.lang.get(), "inbox-error", code, acts.retry),
            Ok(()) => {
                let notes = ready.get().unwrap_or_default().notes;
                if notes.is_empty() {
                    view! { <StateBlock icon=Icon::Inbox title=tr("inbox-empty") body=tr("inbox-empty-body") /> }
                        .into_any()
                } else {
                    view! {
                        <ul class="ib-list">{notes.into_iter().map(row).collect_view()}</ul>
                        {foot}
                    }
                    .into_any()
                }
            }
        }
    };
    let offline_note = move || {
        let kept = ready.with(Option::is_some) && signed_in.get();
        (offline.get() && kept).then(|| {
            let at = loaded_at.get().filter(|a| !a.is_empty());
            let lang = ui.lang.get();
            let text = match at {
                Some(at) => t(lang, "inbox-offline", Some(&args([("time", at)]))),
                None => t(lang, "offline-web", None),
            };
            view! {
                <p class="offline-message t-label-regular" role="status">
                    <IconView icon=Icon::Offline size=18 />
                    <span>{text}</span>
                </p>
            }
        })
    };

    if phone {
        view! {
            {move || match shown.get() {
                Some(n) => {
                    let lang = ui.lang.get();
                    let s = said(lang, &n);
                    let at = when(lang, &n, today, true);
                    let message = matches!(n.kind.as_str(), "message" | "workshop_message");
                    let from = s.from.map(|who| if message { who } else { from_line(lang, who) });
                    view! {
                        <NoteView warning=s.warning from=from.unwrap_or_default() title=s.title body=s.body at=at
                            told=!message opens=s.opens.map(|o| (opens_label(lang, &o), Callback::new(move |_| acts.opens.run(o.clone()))))
                            on_back=acts.close />
                    }.into_any()
                }
                None => view! {
                    <div class="ib ib-phone">
                        <nav class="auth-nav give-nav">
                            <IconButton icon=Icon::Back label=tr("go-back") on_click=acts.leave />
                        </nav>
                        <h1 class="t-large-title">{tr("inbox")}</h1>
                        {offline_note}
                        {list}
                    </div>
                }.into_any(),
            }}
        }
        .into_any()
    } else {
        view! {
            <div class="ib pc-main">
                <section class="list-pane ib-pane" aria-label=tr("inbox")>
                    <h1 class="t-large-title">{tr("inbox")}</h1>
                    {offline_note}
                    {list}
                </section>
                <article class="inspector ib-note" aria-live="polite">
                    {move || shown.get().map(|n| {
                        let lang = ui.lang.get();
                        let s = said(lang, &n);
                        let at = when(lang, &n, today, true);
                        let line = match s.from {
                            Some(who) if s.warning => {
                                let w = t(lang, "note-from-warning", Some(&args([("name", who)])));
                                [at, w].sentences()
                            }
                            Some(who) => [at, from_line(lang, who)].sentences(),
                            None => at,
                        };
                        view! {
                            <h2 class="t-title">{s.title}</h2>
                            <p class="ib-when t-label-regular">{line}</p>
                            {(!s.body.is_empty()).then(|| view! {
                                <p class="t-body note-body"><Pieces pieces=s.body /></p>
                            })}
                            {s.opens.map(|o| {
                                let label = opens_label(lang, &o);
                                view! { <Button label=label on_click=Callback::new(move |_| acts.opens.run(o.clone())) /> }
                            })}
                        }
                    })}
                </article>
            </div>
        }
        .into_any()
    }
}

/// Figma's five notes, and with "kinds" every kind the app writes.
#[cfg(debug_assertions)]
pub fn sample(lang: Lang, kinds: bool) -> Inbox {
    use serde_json::json;
    let pick = |en: &'static str, fr: &'static str, ar: &'static str| match lang {
        Lang::En => en,
        Lang::Fr => fr,
        Lang::Ar => ar,
    };
    let note =
        |id: &str, kind: &str, read: bool, day: &str, time: &str, data: serde_json::Value| Note {
            id: id.into(),
            kind: kind.into(),
            read,
            day: day.into(),
            time: time.into(),
            data,
        };
    let lina = pick("Lina Kaci", "Lina Kaci", "لينا قاسي");
    let embedded = pick("Embedded Systems", "Systèmes embarqués", "الأنظمة المدمجة");
    let mut notes = vec![
        note(
            "n1",
            "result",
            false,
            "2026-12-08",
            "09:12",
            json!({ "workshop": "w1", "outcome": "accepted", "by_name": lina,
            "title": pick("You’re accepted to Embedded Systems", "Tu es accepté à Systèmes embarqués", "قُبلت في الأنظمة المدمجة"),
            "body": [{ "t": pick("Session 1 is Tue 8 Dec at 14:00 in A103. Show your member QR at the door.",
                "La séance 1 est le mar. 8 déc. à 14:00 en A103. Montre ton QR de membre à l’entrée.",
                "الحصة 1 الثلاثاء 8 ديسمبر على 14:00 في A103. أظهر رمز QR الخاص بك عند الباب.") }] }),
        ),
        note(
            "n2",
            "room_change",
            false,
            "2026-12-07",
            "16:40",
            json!({ "workshop": "w1",
            "title": pick("Room change: session 3 moves to Lab B12", "Changement de salle : la séance 3 passe au labo B12", "تغيير القاعة: الحصة 3 تنتقل إلى مخبر B12"),
            "body": pick("Sun 13 Dec, 14:00", "Dim. 13 déc., 14:00", "الأحد 13 ديسمبر، 14:00") }),
        ),
        note(
            "n3",
            "workshop_message",
            true,
            "2026-12-06",
            "18:00",
            json!({ "workshop": "w1", "title": embedded, "from_name": lina,
            "body": [{ "t": pick("bring a laptop with STM32CubeIDE", "apportez un portable avec STM32CubeIDE", "أحضروا حاسوبًا عليه STM32CubeIDE") }] }),
        ),
        note(
            "n4",
            "certificate",
            true,
            "2026-11-28",
            "10:00",
            json!({
            "name": pick("Arduino first steps", "Premiers pas avec Arduino", "الخطوات الأولى مع Arduino"),
            "body": "W-2026-0142" }),
        ),
        note(
            "n5",
            "reminder",
            true,
            "2026-11-20",
            "08:00",
            json!({
            "title": pick("Reminder: PCB design in KiCad closes tonight", "Rappel : Conception de PCB sous KiCad ferme ce soir", "تذكير: تصميم الدارات بـ KiCad يُغلق الليلة") }),
        ),
    ];
    if kinds {
        let by = pick("Nour Hamidi", "Nour Hamidi", "نور حميدي");
        let given = json!([{ "name": "Mentor", "builtin": "mentor" }, { "name": "Robotics lead" }]);
        notes = vec![
            note(
                "k1",
                "title_given",
                false,
                "2026-12-08",
                "11:20",
                json!({ "by_name": by, "titles": given }),
            ),
            note(
                "k2",
                "title_given",
                true,
                "2026-12-08",
                "11:00",
                json!({ "by_name": by, "titles": [{ "name": "Mentor", "builtin": "mentor" }], "workshop": "w1", "workshop_name": embedded }),
            ),
            note(
                "k3",
                "powers_given",
                true,
                "2026-12-07",
                "11:00",
                json!({ "by_name": by }),
            ),
            note(
                "k4",
                "star_given",
                true,
                "2026-12-06",
                "11:00",
                json!({ "by_name": by, "count": 2 }),
            ),
            note(
                "k8",
                "badge",
                true,
                "2026-12-05",
                "18:00",
                json!({ "badge": "b2", "name": "Regular", "builtin": "regular",
                        "why": { "kind": "check_in", "n": 10, "year": true, "place": embedded } }),
            ),
            note(
                "k20",
                "tagged",
                true,
                "2026-12-05",
                "17:30",
                json!({ "album": "a1", "name": embedded, "pictures": 6, "videos": 0 }),
            ),
            note(
                "k19",
                "recap",
                true,
                "2026-12-05",
                "17:00",
                json!({ "year": 2025 }),
            ),
            note(
                "k5",
                "workshop_ticket",
                true,
                "2026-12-05",
                "11:00",
                json!({ "by_name": by, "workshop": "w1", "workshop_name": embedded, "part": "artwork" }),
            ),
            note(
                "k6",
                "message",
                true,
                "2026-12-04",
                "11:00",
                json!({ "by_name": by, "tone": "warning", "title": pick("You missed 3 sessions of Embedded Systems", "Tu as manqué 3 séances de Systèmes embarqués", "غبت عن 3 حصص من الأنظمة المدمجة"),
                "body": [{ "t": pick("You missed 3 sessions without a justification. ", "Tu as manqué 3 séances sans justification. ", "غبت عن 3 حصص دون تبرير. ") },
                    { "t": pick("One more", "Une de plus", "غياب آخر"), "b": true },
                    { "t": pick(" and the certificate won’t be possible. Tell your mentor if something is wrong.", " et le certificat ne sera plus possible. Dis à ton mentor si quelque chose ne va pas.", " ولن تكون الشهادة ممكنة. أخبر مرشدك إن كان هناك أمر ما.") }] }),
            ),
            note(
                "k7",
                "handover_set",
                true,
                "2026-06-20",
                "11:00",
                json!({ "year": 2027, "on_day": "2027-07-01" }),
            ),
            note(
                "k8",
                "handover_cancelled",
                true,
                "2026-06-19",
                "11:00",
                json!({ "year": 2027 }),
            ),
            note(
                "k9",
                "handover_done",
                true,
                "2025-07-01",
                "00:00",
                json!({ "year": 2025 }),
            ),
            note(
                "k11",
                "reminder",
                true,
                "2025-06-30",
                "14:00",
                json!({ "workshop": "w1", "title": embedded, "session": "s1", "n": 1, "day": "2025-07-01", "starts": "14:00", "room": "A103", "when": "day" }),
            ),
            note(
                "k12",
                "seat",
                true,
                "2025-06-30",
                "12:00",
                json!({ "workshop": "w1", "title": embedded, "what": "freed" }),
            ),
            note(
                "k14",
                "session_gone",
                true,
                "2025-06-30",
                "11:50",
                json!({ "workshop": "w1", "title": embedded, "n": 3, "day": "2025-07-06", "starts": "14:00" }),
            ),
            note(
                "k15",
                "group_gone",
                true,
                "2025-06-30",
                "11:40",
                json!({ "workshop": "w1", "title": embedded, "group": pick("Group A", "Groupe A", "الفوج A"), "room": "A103" }),
            ),
            note(
                "k13",
                "meeting",
                true,
                "2025-06-30",
                "11:30",
                json!({ "by_name": by, "meeting": "mt1", "what": "invited", "title": pick("Board meeting", "Réunion du bureau", "اجتماع المكتب"),
                    "on_day": "2025-07-03", "at": "18:00", "place": pick("Club room", "Salle du club", "قاعة النادي") }),
            ),
            note(
                "k10",
                "something_new",
                true,
                "2025-06-30",
                "11:00",
                json!({}),
            ),
        ];
    }
    Inbox {
        unread: notes.iter().filter(|n| !n.read).count() as u32,
        older: kinds,
        notes,
    }
}

/// Debug page `#inbox-…`.
#[cfg(debug_assertions)]
#[component]
pub fn InboxPreview(#[prop(into)] state: String) -> impl IntoView {
    use crate::screens::shell::{PcShell, Tool, use_pc};
    let ui = expect_context::<Ui>();
    let lang = ui.lang.get_untracked();
    let is = |l: &[&str]| l.contains(&state.as_str());
    let kinds = is(&["kinds", "olderfailed", "olderloading", "warning"]);
    let shown = match state.as_str() {
        "loading" => Load::Loading,
        "error" => Load::Error("D-503".into()),
        "empty" => Load::Ready(Inbox::default()),
        _ => Load::Ready(sample(lang, kinds)),
    };
    let st = RwSignal::new(shown);
    let open = RwSignal::new(match state.as_str() {
        "note" => Some("n1".to_string()),
        "message" => Some("n3".to_string()),
        "warning" => Some("k6".to_string()),
        _ => None,
    });
    let older = Older {
        going: RwSignal::new(state == "olderloading"),
        failed: RwSignal::new((state == "olderfailed").then(|| "D-503".to_string())),
    };
    let fresh = RwSignal::new(None::<String>);
    let nothing = Callback::new(|_: ()| ());
    let acts = Acts {
        pick: Callback::new(move |id| open.set(Some(id))),
        close: Callback::new(move |_| open.set(None)),
        leave: nothing,
        opens: Callback::new(|_| ()),
        older: nothing,
        retry: nothing,
        log_in: nothing,
    };
    let (offline, signed_in) = (state == "offline", state != "visitor");
    let today = Day {
        year: 2026,
        month: 12,
        day: 8,
    };
    let screen = move |phone: bool| {
        view! {
            <InboxScreen state=st phone=phone signed_in=signed_in offline=offline
                loaded_at=Signal::stored(offline.then(|| "09:40".to_string())) open=open fresh=fresh
                older=older acts=acts today=today />
        }
    };
    let pc = use_pc();
    // As the app does: on PC the first note is open.
    if pc.get_untracked() && open.with_untracked(Option::is_none) && signed_in {
        let first = st.with_untracked(|s| match s {
            Load::Ready(i) => i.notes.first().map(|n| n.id.clone()),
            _ => None,
        });
        open.set(first);
    }
    view! {
        <Show when=move || pc.get() fallback=move || view! { <div class="edit-phone">{screen(true)}</div> }>
            <PcShell expanded=RwSignal::new(true)
                tools=Signal::stored(vec![Tool::WorkshopManagement, Tool::Media])
                selected=RwSignal::new("inbox")>
                {screen(false)}
            </PcShell>
        </Show>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn note(kind: &str, day: &str, data: serde_json::Value) -> Note {
        Note {
            kind: kind.into(),
            day: day.into(),
            time: "09:12".into(),
            data,
            ..Note::default()
        }
    }
    const TODAY: Day = Day {
        year: 2026,
        month: 12,
        day: 8,
    };

    #[test]
    fn says_when_it_came() {
        let at = |d: &str, whole| when(Lang::En, &note("x", d, json!({})), TODAY, whole);
        assert_eq!(at("2026-12-08", false), "Today, 09:12");
        assert_eq!(at("2026-12-07", false), "Yesterday");
        assert_eq!(at("2026-12-07", true), "Yesterday, 09:12");
        assert_eq!(at("2026-12-04", false), "Fri 4 Dec, 09:12");
        assert_eq!(at("2026-11-28", false), "28 Nov");
        assert_eq!(at("2026-11-28", true), "Sat 28 Nov, 09:12");
        assert_eq!(at("2025-11-28", false), "28 Nov 2025");
        // A phone behind Algiers' clock.
        assert_eq!(at("2026-12-09", true), "Wed 9 Dec, 09:12");
    }

    #[test]
    fn every_kind_says_something() {
        for lang in [Lang::En, Lang::Fr, Lang::Ar] {
            for kind in [
                "title_given",
                "powers_given",
                "star_given",
                "workshop_ticket",
                "handover_set",
                "handover_cancelled",
                "handover_done",
                "message",
                "result",
                "workshop_message",
                "seat",
                "task",
                "ticket",
                "meeting",
                "badge",
                "recap",
                "tagged",
            ] {
                for data in [json!({}), json!(null), json!({ "title": 3, "body": {} })] {
                    let n = note(kind, "2026-12-08", data);
                    let s = said(lang, &n);
                    assert!(!s.title.trim().is_empty() && !s.row.is_empty(), "{kind}");
                    assert!(caption(lang, &n, &s, TODAY).contains("09:12"));
                }
            }
        }
    }

    #[test]
    fn tagged_says_how_many_and_where() {
        let of = |lang, pictures, videos| {
            let data = json!({ "album": "a", "name": "Embedded Systems", "pictures": pictures, "videos": videos });
            let s = said(lang, &note("tagged", "2026-12-08", data));
            assert_eq!(plain(&s.body), "Embedded Systems");
            assert_eq!(s.opens, Some(Opens::Pictures));
            s.title.replace(['\u{2068}', '\u{2069}'], "")
        };
        assert_eq!(of(Lang::En, 1, 0), "You’re in a picture");
        assert_eq!(of(Lang::En, 6, 0), "You’re in 6 pictures");
        assert_eq!(of(Lang::En, 0, 2), "You’re in 2 videos");
        assert_eq!(of(Lang::En, 1, 1), "You’re in 2 pictures and videos");
        assert_eq!(of(Lang::Fr, 0, 1), "Tu es dans une vidéo");
        assert_eq!(of(Lang::Ar, 2, 0), "أنت في صورتين");
    }

    #[test]
    fn a_ticket_says_what_happened() {
        let s = said(
            Lang::En,
            &note(
                "ticket",
                "2026-12-08",
                json!({ "task": "k", "title": "Poster", "what": "reply", "by_name": "Sofiane", "line": "Can we use it?" }),
            ),
        );
        assert_eq!(
            s.title.replace(['\u{2068}', '\u{2069}'], ""),
            "Sofiane replied on Poster"
        );
        assert_eq!(plain(&s.body), "Can we use it?");
        assert_eq!(s.opens, Some(Opens::Ticket("k".into())));
        let s = said(
            Lang::En,
            &note(
                "ticket",
                "2026-12-08",
                json!({ "task": "k", "title": "Poster", "what": "new" }),
            ),
        );
        assert_eq!(plain(&s.body), "Poster");
    }

    #[test]
    fn a_meeting_says_when_and_where() {
        let bare = |s: &str| s.replace(['\u{2068}', '\u{2069}'], "");
        let said_of = |what: &str| {
            said(
                Lang::En,
                &note(
                    "meeting",
                    "2026-12-08",
                    json!({ "meeting": "m", "what": what, "by_name": "Meriem Kaci", "title": "Board meeting",
                        "on_day": "2026-12-14", "at": "18:00", "place": "Club room" }),
                ),
            )
        };
        let s = said_of("invited");
        assert_eq!(bare(&s.title), "Meriem Kaci invited you to a meeting");
        assert_eq!(
            bare(&plain(&s.body)),
            "Board meeting, Mon 14 Dec, 18:00, Club room"
        );
        assert_eq!(s.opens, Some(Opens::Meeting("m".into())));
        // Cancelled, it is gone: nothing to open.
        assert_eq!(said_of("cancelled").opens, None);
    }

    #[test]
    fn a_session_or_a_group_that_went() {
        let bare = |s: &str| s.replace(['\u{2068}', '\u{2069}'], "");
        let said_of = |lang, kind, data| {
            let s = said(lang, &note(kind, "2026-12-08", data));
            (bare(&s.title), bare(&plain(&s.body)), s.opens)
        };
        let gone = json!({ "workshop": "w", "title": "PCB", "n": 3, "day": "2026-12-13", "starts": "14:00" });
        assert_eq!(
            said_of(Lang::En, "session_gone", gone),
            (
                "Cancelled: PCB, session 3".into(),
                "It was on Sun 13 Dec, 14:00".into(),
                Some(Opens::Workshop("w".into()))
            )
        );
        let moved = json!({ "workshop": "w", "title": "PCB", "group": "Group A", "room": "A103" });
        assert_eq!(
            said_of(Lang::En, "group_gone", moved),
            (
                "PCB: you’re now in Group A".into(),
                "Room: A103".into(),
                Some(Opens::Status("w".into()))
            )
        );
        let none = json!({ "workshop": "w", "title": "PCB", "room": "A103" });
        let (title, body, _) = said_of(Lang::En, "group_gone", none);
        assert_eq!(title, "PCB: no more groups");
        assert_eq!(body, "Come at the times on the workshop’s page.");
    }

    #[test]
    fn opens_what_it_is_about() {
        let opens = |kind, data| said(Lang::En, &note(kind, "2026-12-08", data)).opens;
        assert_eq!(
            opens("result", json!({ "workshop": "w" })),
            Some(Opens::Status("w".into()))
        );
        assert_eq!(
            opens("reminder", json!({ "workshop": "w" })),
            Some(Opens::Workshop("w".into()))
        );
        assert_eq!(
            opens(
                "workshop_ticket",
                json!({ "workshop": "w", "part": "seats" })
            ),
            Some(Opens::Part {
                workshop: "w".into(),
                part: "seats".into()
            })
        );
        assert_eq!(opens("message", json!({ "title": "Hi" })), None);
        let seat = json!({ "workshop": "w", "title": "PCB", "what": "freed" });
        let s = said(Lang::En, &note("seat", "2026-12-07", seat));
        assert_eq!(
            s.title.replace(['\u{2068}', '\u{2069}'], ""),
            "Your seat in PCB was freed"
        );
        assert_eq!(s.opens, Some(Opens::Status("w".into())));
        let task = json!({ "workshop": "w", "task": "t", "n": 3, "title": "Read it",
            "what": "reopened", "until": "2026-12-14T23:59" });
        let s = said(Lang::En, &note("task", "2026-12-12", task));
        let bare = |s: &str| s.replace(['\u{2068}', '\u{2069}'], "");
        assert_eq!(bare(&s.title), "Reopened for you: Task 3. Read it");
        assert_eq!(bare(&plain(&s.body)), "Until Mon 14 Dec, 23:59");
        assert_eq!(
            s.opens,
            Some(Opens::Task {
                workshop: "w".into(),
                task: "t".into()
            })
        );
        // One the app doesn't know yet still names the workshop.
        let later = json!({ "workshop": "w", "title": "PCB", "what": "moved" });
        assert_eq!(
            said(Lang::En, &note("seat", "2026-12-07", later)).title,
            "PCB"
        );
        let reminder = json!({ "workshop": "w", "title": "PCB", "session": "s", "n": 2,
            "day": "2026-12-08", "starts": "14:00", "when": "hour" });
        let s = said(Lang::En, &note("reminder", "2026-12-08", reminder));
        // Without the marks that keep each name's own direction.
        let bare = s.title.replace(['\u{2068}', '\u{2069}'], "");
        assert_eq!(bare, "Reminder: PCB, session 2");
        assert_eq!(plain(&s.body), "Tue 8 Dec, 14:00");
        assert_eq!(
            s.opens,
            Some(Opens::Answer {
                workshop: "w".into(),
                session: "s".into()
            })
        );
    }

    #[test]
    fn a_long_note_is_cut_between_words() {
        assert_eq!(short("one two three", 40), "one two three");
        assert_eq!(short("one two, three", 10), "one two…");
    }
}
