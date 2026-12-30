//! Debug addresses of Inactive members (P8.02), Active again (P8.03) and the sample of a
//! person's Attendance (P8.04): Figma's people on Tue 8 Dec 2026.

use leptos::prelude::*;
use serde_json::json;
use wameedh_core::Lang;
use wameedh_supa::inactive::{Attendance, InactiveMembers};

use crate::app::Ui;
use crate::screens::inactive::{
    Acts, InactiveLook, InactivePage, InactiveState, Said, given_back, removed,
};
use crate::screens::shell::{PcShell, Tool, use_pc};

fn say(lang: Lang, en: &str, fr: &str, ar: &str) -> String {
    match lang {
        Lang::En => en,
        Lang::Fr => fr,
        Lang::Ar => ar,
    }
    .into()
}

/// Amina's nine sessions, six of them drawn.
pub fn came_sample(lang: Lang) -> Attendance {
    let es = say(
        lang,
        "Embedded Systems",
        "Systèmes embarqués",
        "الأنظمة المدمجة",
    );
    let pcb = say(lang, "PCB design", "Conception de PCB", "تصميم PCB");
    let open = say(lang, "Open day", "Portes ouvertes", "الأبواب المفتوحة");
    let exam = say(
        lang,
        "exam the next day",
        "examen le lendemain",
        "امتحان في اليوم التالي",
    );
    serde_json::from_value(json!({
        "accepted": 9, "came": 7, "justified": 1, "absent": 1, "late": 1,
        "events": [
            { "session": "e3", "name": es, "n": 3, "day": "2026-12-08", "status": "present", "at": "18:04" },
            { "session": "e2", "name": es, "n": 2, "day": "2026-12-01", "status": "present", "at": "18:21" },
            { "session": "r1", "name": "Roboko 2026", "n": 1, "day": "2026-11-28", "status": "present" },
            { "session": "e1", "name": es, "n": 1, "day": "2026-11-24", "status": "justified", "reason": exam, "may": true },
            { "session": "o1", "name": open, "n": 1, "day": "2026-11-14", "status": "present" },
            { "session": "p1", "name": pcb, "n": 1, "day": "2026-11-02", "status": "absent", "may": true }
        ]
    }))
    .expect("the sample")
}

fn sample(lang: Lang, long: bool) -> InactiveMembers {
    let title = |id: &str| {
        let (builtin, name) = match id {
            "member" => (Some("member"), "Member"),
            "media" => (Some("media_team"), "Media team"),
            "logistics" => (None, "Logistics"),
            _ => (None, "Events"),
        };
        let name = match (id, lang) {
            ("logistics", Lang::Fr) => "Logistique",
            ("logistics", Lang::Ar) => "اللوجستيك",
            ("events", Lang::Fr) => "Événements",
            ("events", Lang::Ar) => "الفعاليات",
            _ => name,
        };
        json!({ "id": id, "name": name, "builtin": builtin })
    };
    let person = |id: &str,
                  name: String,
                  titles: &[&str],
                  checked: Option<&str>,
                  task: Option<&str>| {
        json!({ "id": id, "name": name, "titles": titles.iter().map(|x| title(x)).collect::<Vec<_>>(),
                "checked": checked, "task": task, "may": true })
    };
    let karim = if long {
        "Mohamed El Amine Abderrahmane Bouzid Benabdelkader".into()
    } else {
        say(lang, "Karim Bouzid", "Karim Bouzid", "كريم بوزيد")
    };
    let selma = say(lang, "Selma Hamdi", "Selma Hamdi", "سلمى حمدي");
    let anis = say(lang, "Anis Ferhat", "Anis Ferhat", "أنيس فرحات");
    let more: &[&str] = if long {
        &["member", "media", "logistics", "events"]
    } else {
        &["member"]
    };
    serde_json::from_value(json!({
        "months": 6, "may": true,
        "inactive": [
            person("k", karim, more, Some("2026-05-12"), None),
            person("s", selma.clone(), &["member", "media"], Some("2026-05-03"), Some("2026-04-26")),
            person("a", anis.clone(), &["member"], None, None),
            person("i", say(lang, "Ilyes Kaddour", "Ilyes Kaddour", "إلياس قدور"), &["member", "logistics"], Some("2026-04-30"), Some("2026-05-04")),
            person("h", say(lang, "Hana Mansouri", "Hana Mansouri", "هناء منصوري"), &["member"], Some("2026-04-21"), None),
            person("y", say(lang, "Yanis Belhadj", "Yanis Belhadj", "يانيس بلحاج"), &["member", "events"], Some("2026-04-15"), Some("2026-04-15"))
        ],
        "again": [
            { "id": "s2", "name": selma, "titles": [title("member"), title("media")], "taken": "2026-11-01",
              "did": "check_in", "day": "2026-12-08", "place": say(lang, "Embedded Systems", "Systèmes embarqués", "الأنظمة المدمجة"), "may": true },
            { "id": "a2", "name": anis, "titles": [title("member")], "taken": "2026-11-01",
              "did": "handed_in", "day": "2026-12-07", "place": say(lang, "Intro to Arduino", "Initiation à Arduino", "مدخل إلى Arduino"), "may": true }
        ]
    }))
    .expect("the sample")
}

#[component]
pub fn InactivePreview(state: String) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let lang = ui.lang.get_untracked();
    let look = InactiveLook::new();
    let mut all = sample(lang, state == "long");
    let two = vec!["k".to_string(), "s".to_string()];
    match state.as_str() {
        "picked" => look.picked.set(two),
        "remove" | "keeps" | "removing" => {
            look.picked.set(two);
            look.remove(&all);
            if state == "keeps" {
                look.leaving.with_untracked(|l| l[1].titles[0].1.set(false));
            }
            look.busy.set(state == "removing");
        }
        "removed" => {
            let names: Vec<_> = all.inactive.drain(..2).map(|p| p.name).collect();
            look.said.set(Some(Said {
                text: removed(lang, &names),
                batch: Some("b".into()),
            }));
        }
        "notremoved" => {
            look.picked.set(two);
            look.failed.set(Some("D-500".into()));
        }
        "empty" => {
            all.inactive.clear();
            all.again.clear();
        }
        "again" => look.tab.set("again".into()),
        "give" => {
            look.tab.set("again".into());
            look.give(&all.again[0]);
        }
        "given" => {
            look.tab.set("again".into());
            let p = all.again.remove(0);
            look.said.set(Some(Said {
                text: given_back(lang, &p.name, &p.titles),
                batch: None,
            }));
        }
        "againempty" => {
            look.tab.set("again".into());
            all.again.clear();
        }
        _ => {}
    }
    let offline = state == "offline";
    let st = RwSignal::new(match state.as_str() {
        "loading" => InactiveState::Loading,
        "error" => InactiveState::Error("D-503".into()),
        _ => InactiveState::Ready(all),
    });
    let acts = Acts {
        remove: Callback::new(|_| ()),
        undo: Callback::new(|_| ()),
        give: Callback::new(|_| ()),
        after: Callback::new(|_| ()),
        notify: Signal::stored(Some(Callback::new(|_| ()))),
        retry: Callback::new(|_| ()),
        back: Callback::new(|_| ()),
    };
    let screen = move |phone: bool| {
        view! {
            <InactivePage state=st look=look offline=Signal::stored(offline)
                loaded_at=Signal::stored(offline.then(|| "09:40".to_string())) this_year=2026 acts=acts phone=phone />
        }
    };
    let pc = use_pc();
    view! {
        <Show when=move || pc.get() fallback=move || view! { <div class="edit-phone">{screen(true)}</div> }>
            <PcShell expanded=RwSignal::new(true)
                tools=Signal::stored(vec![Tool::People, Tool::WorkshopManagement, Tool::CheckIn, Tool::Media, Tool::Logistics])
                selected=RwSignal::new("people")>
                {screen(false)}
            </PcShell>
        </Show>
    }
}
