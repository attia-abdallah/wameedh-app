//! Debug addresses of the club's calendar (P6.24): Figma's week, on Sun 14 Dec 2025.

use leptos::prelude::*;
use serde_json::{Value, json};
use wameedh_core::Lang;
use wameedh_supa::calendar::Calendar as Page;
use wameedh_supa::meetings::Page as MeetingPage;

use super::achievements::nothing;
use crate::app::Ui;
use crate::screens::calendar::{Calendar, CalendarActs, CalendarState, Look};
use crate::screens::shell::{PcShell, Tool, use_pc};
use crate::shared::load::Load;

fn page(lang: Lang, state: &str) -> Page {
    let say = |en: &str, fr: &str, ar: &str| {
        match lang {
            Lang::En => en,
            Lang::Fr => fr,
            Lang::Ar => ar,
        }
        .to_string()
    };
    let workshop = say("Embedded Systems", "Systèmes embarqués", "الأنظمة المدمجة");
    let room = say("Room B12", "Salle B12", "القاعة B12");
    let club = say("Club room", "Local du club", "قاعة النادي");
    let board = say("Board meeting", "Réunion du bureau", "اجتماع المكتب");
    let session = |n: u32, day: &str, mine: bool| {
        json!({ "kind": "session", "id": format!("s{n}"), "day": day, "time": "10:00", "name": workshop,
            "slug": "embedded", "number": n, "place": room, "mine": mine })
    };
    let holidays = json!({ "kind": "period", "id": "p1", "day": "2025-12-20", "ends_day": "2026-01-03", "mine": true,
        "title": say("Winter holidays", "Vacances d’hiver", "عطلة الشتاء") });
    let (today, items): (&str, Vec<Value>) = match state {
        "empty" => ("2025-12-14", vec![]),
        "nomine" => (
            "2025-12-14",
            vec![session(2, "2025-12-15", false), holidays],
        ),
        "exams" => (
            "2026-01-04",
            vec![
                json!({ "kind": "period", "id": "p2", "day": "2026-01-04", "ends_day": "2026-01-15", "mine": true, "paused": true,
                    "title": say("Exams", "Examens", "الامتحانات") }),
                json!({ "kind": "session", "id": "s9", "day": "2026-01-18", "time": "10:00", "name": "KiCad 2", "slug": "kicad", "number": 1, "place": room }),
                json!({ "kind": "meeting", "id": "m2", "day": "2026-01-20", "time": "18:00", "title": board, "place": club }),
            ],
        ),
        _ => {
            let video = if state == "long" {
                say(
                    "Roboko video, final cut with the teams’ interviews, the subtitles in three languages and the short one for Instagram",
                    "Vidéo Roboko, montage final avec les interviews des équipes, les sous-titres en trois langues et la version courte pour Instagram",
                    "فيديو Roboko، النسخة النهائية مع مقابلات الفرق والترجمة بثلاث لغات والنسخة القصيرة لـ Instagram",
                )
            } else {
                say(
                    "Roboko video, final cut",
                    "Vidéo Roboko, montage final",
                    "فيديو Roboko، النسخة النهائية",
                )
            };
            (
                "2025-12-14",
                vec![
                    session(1, "2025-12-14", true),
                    json!({ "kind": "meeting", "id": "m1", "day": "2025-12-14", "time": "18:00", "title": board, "place": club, "mine": true }),
                    session(2, "2025-12-15", false),
                    session(3, "2025-12-16", false),
                    json!({ "kind": "task", "id": "t1", "day": "2025-12-16", "time": "23:59", "title": video,
                        "to": [{ "title": "x", "name": "Media team", "builtin": "media_team" }, { "id": "u", "name": say("Nour Hamidi", "Nour Hamidi", "نور حميدي") }] }),
                    json!({ "kind": "task", "id": "t2", "day": "2025-12-16", "time": "23:59", "mine": true,
                        "title": say("Photos of session 1 to Media", "Photos de la séance 1 aux médias", "صور الحصة 1 إلى الإعلام") }),
                    json!({ "kind": "meeting", "id": "m3", "day": "2025-12-17", "time": "13:00", "place": room,
                        "title": say("Media team meeting", "Réunion de l’équipe médias", "اجتماع فريق الإعلام") }),
                    json!({ "kind": "project_task", "id": "t3", "day": "2025-12-18", "time": "23:59", "project": "p", "name": say("Line follower Nour", "Suiveur de ligne Nour", "متتبع الخط نور"),
                        "title": say("Route the motor board", "Router la carte moteurs", "تخطيط لوحة المحركات") }),
                    holidays,
                ],
            )
        }
    };
    serde_json::from_value(json!({ "today": today, "last": "2026-02-07", "items": items }))
        .unwrap_or_default()
}

fn meeting(lang: Lang) -> MeetingPage {
    let say = |en: &str, fr: &str, ar: &str| {
        match lang {
            Lang::En => en,
            Lang::Fr => fr,
            Lang::Ar => ar,
        }
        .to_string()
    };
    let point = |s: String| json!([{ "t": s }]);
    serde_json::from_value(json!({
        "id": "m1", "title": "Board meeting", "day": "2025-12-14", "time": "18:00", "place": "Club room",
        "to": [{ "title": "b", "name": say("The board", "Le bureau", "المكتب"), "people": 9 }, { "id": "k", "name": "Dr. Karim Benali", "people": 1 }],
        "programme": [{ "k": "ol", "items": [
            point(say("Embedded Systems results", "Résultats de Systèmes embarqués", "نتائج الأنظمة المدمجة")),
            point(say("Roboko trip budget", "Budget du voyage Roboko", "ميزانية رحلة Roboko")),
            point(say("3D printer rules", "Règles de l’imprimante 3D", "قواعد الطابعة ثلاثية الأبعاد")) ] }]
    }))
    .unwrap_or_default()
}

#[component]
pub fn CalendarPreview(state: String) -> impl IntoView {
    let state: &'static str = state.leak();
    let ui = expect_context::<Ui>();
    let pc = use_pc();
    let lang = ui.lang.get_untracked();
    let all = StoredValue::new(match state {
        "loading" => CalendarState::Loading,
        "error" => Load::Error("D-503".into()),
        _ => Load::Ready(page(lang, state)),
    });
    let look = Look::new();
    look.mine.set(matches!(state, "mine" | "nomine"));
    let chosen = match state {
        "loading" | "error" | "empty" => None,
        "session" => Some("s1"),
        "task" => Some("t1"),
        "holiday" | "nomine" => Some("p1"),
        "exams" => Some("s9"),
        _ => Some("m1"),
    };
    look.item.set(chosen.map(str::to_string));
    let beside = StoredValue::new(match state {
        "meetingwaits" => Load::Loading,
        "meetingerror" => Load::Error("D-500".into()),
        _ => Load::Ready(meeting(lang)),
    });
    let at = (state == "offline").then(|| "2025-12-13 22:10".to_string());
    let acts = CalendarActs {
        back: nothing(),
        retry: nothing(),
        open: nothing(),
        pdf: nothing(),
        retry_meeting: nothing(),
    };
    let one = StoredValue::new(move |phone: bool| {
        view! {
            <Calendar state=Signal::derive(move || all.get_value()) loaded_at=Signal::stored(at.clone()) look=look
                meeting=Signal::derive(move || beside.get_value()) offline=Signal::stored(state == "offline") acts=acts phone=phone />
        }
    });
    let phone = move || view! { <div class="edit-phone"><div class="pj pj-paged">{one.with_value(|o| o(true))}</div></div> };
    let tools = vec![Tool::People, Tool::WorkshopManagement, Tool::Media];
    view! {
        <Show when=move || pc.get() fallback=phone>
            <PcShell expanded=RwSignal::new(true) tools=Signal::stored(tools.clone()) selected=RwSignal::new("club")>
                {one.with_value(|o| o(false))}
            </PcShell>
        </Show>
    }
}
