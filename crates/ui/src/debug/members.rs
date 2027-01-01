//! Debug addresses of Members (P6.22): Figma's teams, and who is in them.

use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::members::{Member, Members as Page, Place, Team};
use wameedh_supa::people::PublicProfile;

use super::achievements::nothing;
use crate::app::Ui;
use crate::screens::members::{Look, Members, MembersActs, MembersState};
use crate::screens::public_profile::ProfileState;
use crate::screens::shell::{PcShell, Tool, use_pc};
use crate::shared::load::Load;

/// A team, its people with their title, by their place in `NAMES`.
type Places = (&'static str, &'static [(usize, &'static str)], usize);

const NAMES: [(&str, &str, &str, &str); 14] = [
    ("Abdallah Attia", "عبد الله عطية", "L3", ""),
    (
        "Amina Belkacem",
        "أمينة بلقاسم",
        "L3",
        "Photography, Lightroom",
    ),
    ("Anis Ferhat", "أنيس فرحات", "L2", ""),
    ("Ayoub Bensalem", "أيوب بن سالم", "M1", "KiCad"),
    ("Bilal Kaci", "بلال قاسي", "L1", ""),
    ("Lina Haddad", "لينا حداد", "L2", "KiCad, soldering, STM32"),
    ("Mahdi Haddad", "مهدي حداد", "L3", "KiCad, Python"),
    ("Mehdi Saadi", "مهدي سعدي", "M2", "KiCad, LTspice"),
    ("Meriem Talbi", "مريم طالبي", "L3", ""),
    ("Nour Hamidi", "نور حميدي", "M1", ""),
    ("Rania Saidi", "رانيا سعيدي", "L2", "KiCad"),
    ("Sara Meziane", "سارة مزيان", "L3", ""),
    ("Yacine Ouali", "ياسين والي", "M2", ""),
    ("Yasmine Cherif", "ياسمين شريف", "L1", ""),
];

const TEAMS: [Places; 8] = [
    (
        "board",
        &[
            (0, "president"),
            (9, "vice_president"),
            (1, "head_of_media"),
        ],
        7,
    ),
    (
        "media",
        &[(1, "head_of_media"), (10, "media_team"), (11, "media_team")],
        14,
    ),
    (
        "projects",
        &[
            (12, "head_of_projects"),
            (5, "project_head"),
            (7, "project_head"),
        ],
        21,
    ),
    (
        "logistics",
        &[(3, "head_of_logistics"), (4, "logistics"), (6, "logistics")],
        9,
    ),
    ("sponsoring", &[(8, "sponsoring"), (2, "sponsoring")], 2),
    ("external_relations", &[(8, "external_relations")], 1),
    ("learning", &[(7, "learning"), (13, "learning")], 2),
    ("events", &[(11, "events"), (4, "events")], 2),
];

fn page(lang: Lang) -> Page {
    let ar = lang == Lang::Ar;
    let id = |k: usize| format!("m{k}");
    let mut people: Vec<Member> = NAMES
        .iter()
        .enumerate()
        .map(|(k, (name, name_ar, level, skills))| {
            let title = TEAMS
                .iter()
                .flat_map(|t| t.1)
                .find(|p| p.0 == k)
                .map_or("member", |p| p.1);
            Member {
                id: id(k),
                name: if ar { name_ar } else { name }.to_string(),
                username: Some(name.split(' ').next().unwrap_or_default().to_lowercase()),
                title: title.into(),
                builtin: Some(title.into()),
                level: Some(level.to_string()),
                skills: Some(skills.to_string()).filter(|s| !s.is_empty()),
            }
        })
        .collect();
    // Everyone else, from A to Z after them.
    let more = if ar { "سليم" } else { "Zaki" };
    for k in 0..118 {
        people.push(Member {
            id: format!("x{k}"),
            name: format!("{more} {}", k + 1),
            title: "member".into(),
            builtin: Some("member".into()),
            ..Member::default()
        });
    }
    let teams = TEAMS
        .iter()
        .map(|(key, places, n)| {
            let at = |who: String, title: &str| Place {
                id: who,
                title: title.to_string(),
                builtin: Some(title.to_string()),
            };
            let first = places.iter().map(|(k, title)| at(id(*k), title));
            let rest = (0..n - places.len()).map(|k| at(format!("x{k}"), "member"));
            Team {
                id: key.to_string(),
                builtin: Some(key.to_string()),
                name: key.to_string(),
                people: first.chain(rest).collect(),
            }
        })
        .collect();
    Page { teams, people }
}

fn profile(lang: Lang) -> PublicProfile {
    let ar = lang == Lang::Ar;
    let skills = match lang {
        Lang::En => "Photography, Lightroom",
        Lang::Fr => "Photographie, Lightroom",
        Lang::Ar => "التصوير، Lightroom",
    };
    let given = match lang {
        Lang::En => "Photo for makers",
        Lang::Fr => "Photo pour makers",
        Lang::Ar => "التصوير للصنّاع",
    };
    serde_json::from_value(serde_json::json!({
        "id": "m1", "full_name": if ar { "أمينة بلقاسم" } else { "Amina Belkacem" }, "username": "amina.bk",
        "level": "L3", "since": "2024-10-01", "titles": [{ "name": "Head of media", "builtin": "head_of_media" }],
        "answers": [{ "key": "skills", "kind": "text", "label": { "en": "Skills", "fr": "Compétences", "ar": "المهارات" }, "value": skills }],
        "contacts": [{ "kind": "github", "value": "aminabk" }],
        "given": [{ "name": given, "day": "2026-11-14" }]
    }))
    .unwrap_or_default()
}

#[component]
pub fn MembersPreview(state: String) -> impl IntoView {
    let state: &'static str = state.leak();
    let ui = expect_context::<Ui>();
    let pc = use_pc();
    let lang = ui.lang.get_untracked();
    let all = match state {
        "loading" => MembersState::Loading,
        "error" => Load::Error("D-500".into()),
        "notyours" => Load::Ready(None),
        _ => Load::Ready(Some(page(lang))),
    };
    let look = Look::new();
    look.a_to_z.set(state == "atoz");
    let query = match state {
        "skill" => "KiCad",
        "nomatch" => "Arduino Mega",
        "name" if lang == Lang::Ar => "حداد",
        "name" => "Haddad",
        _ => "",
    };
    look.query.set(query.into());
    look.team.set((state == "team").then(|| "media".into()));
    look.person
        .set((state != "loading").then(|| "m1".to_string()));
    let beside = match state {
        "loading" | "personwaits" => ProfileState::Loading,
        "persongone" => ProfileState::NotFound,
        _ => ProfileState::Ready(Box::new(profile(lang))),
    };
    let at = (state == "offline").then(|| "2026-12-07 21:40".to_string());
    let acts = MembersActs {
        back: nothing(),
        retry: nothing(),
        person: nothing(),
        profile: nothing(),
        ticket: nothing(),
        retry_person: nothing(),
    };
    let all = StoredValue::new(all);
    let beside = StoredValue::new(beside);
    let one = move |phone: bool| {
        view! {
            <Members state=Signal::derive(move || all.get_value()) loaded_at=Signal::stored(at.clone()) look=look
                beside=Signal::derive(move || beside.get_value()) me=Signal::stored(None::<String>) offline=Signal::stored(state == "offline") acts=acts phone=phone />
        }
    };
    let one = StoredValue::new(one);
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
