//! Debug addresses of Badges and stars (P8.01): Figma's badges on Tue 8 Dec 2026, without
//! On a team and Builder, which come with projects and events.

use leptos::prelude::*;
use serde_json::{Value, json};
use wameedh_core::Lang;
use wameedh_supa::badges::{BadgesAdmin, Had, Holder, MyBadges};
use wameedh_supa::people::FoundPerson;

use crate::app::Ui;
use crate::screens::badge_form::Sending;
use crate::screens::badge_words::BadgeMarks;
use crate::screens::badges::{
    Acts, BadgesLook, BadgesPage, BadgesState, Number, Said, Undo, confirmed,
};
use crate::screens::certificates_confirm::with;
use crate::screens::media::Thumbs;
use crate::screens::my_badges::{MyBadgesPage, MyBadgesState};
use crate::screens::shell::{PcShell, Tool, use_pc};

fn say(lang: Lang, en: &str, fr: &str, ar: &str) -> String {
    match lang {
        Lang::En => en,
        Lang::Fr => fr,
        Lang::Ar => ar,
    }
    .into()
}

/// Every mark is the picture of a board.
pub fn marks() -> BadgeMarks {
    let urls = RwSignal::new(std::collections::HashMap::new());
    BadgeMarks(Thumbs {
        urls,
        want: Callback::new(move |id: String| {
            let u = crate::screens::public_profile::bytes_url(include_bytes!(
                "../../assets/debug-media/01.jpg"
            ));
            urls.update(|m| {
                m.insert(id, u.unwrap_or_default());
            });
        }),
    })
}

/// Amina's five, as everyone sees them; hers say how many people have each too.
pub fn had(lang: Lang) -> Vec<Had> {
    let finalist = say(
        lang,
        "Roboko 2026 finalist",
        "Finaliste Roboko 2026",
        "متأهل لنهائي Roboko 2026",
    );
    let final_ = say(
        lang,
        "Reached the final at Roboko 2026, Algiers.",
        "A atteint la finale de Roboko 2026, à Alger.",
        "وصل إلى نهائي Roboko 2026 في الجزائر العاصمة.",
    );
    let by = say(lang, "Abdallah Attia", "Abdallah Attia", "عبد الله عطية");
    serde_json::from_value(json!([
        { "id": "b1", "name": "Came to a workshop", "builtin": "came", "icon": "bulb", "about": "Came to a Wameedh workshop and checked in.", "day": "2025-10-14", "people": 214 },
        { "id": "b2", "name": "Regular", "builtin": "regular", "icon": "check", "day": "2026-12-01", "people": 61 },
        { "id": "b3", "name": "Certified", "builtin": "certified", "icon": "certificate", "day": "2026-01-20", "people": 128 },
        { "id": "b4", "name": "Helping hand", "builtin": "helping", "icon": "people", "day": "2026-11-14", "people": 47 },
        { "id": "b7", "name": finalist, "icon": "trophy", "picture": "p", "about": final_, "day": "2026-05-03", "by": by, "people": 4 }
    ]))
    .expect("the sample")
}

fn admin(lang: Lang) -> BadgesAdmin {
    let es = say(
        lang,
        "Embedded Systems",
        "Systèmes embarqués",
        "الأنظمة المدمجة",
    );
    let pcb = say(lang, "PCB design", "Conception de PCB", "تصميم PCB");
    let intro = say(
        lang,
        "Intro to Arduino",
        "Initiation à Arduino",
        "مدخل إلى Arduino",
    );
    let rule = |when: &str, at: &str, times: u32, year: bool| json!([{ "when": when, "at": at, "times": times, "year": year }]);
    let yanis = say(lang, "Yanis Belhadj", "Yanis Belhadj", "يانيس بلحاج");
    let lina = say(lang, "Lina Saadi", "Lina Saadi", "لينا سعدي");
    let rami = say(lang, "Rami Ziani", "Rami Ziani", "رامي زياني");
    let hana = say(lang, "Hana Mansouri", "Hana Mansouri", "هناء منصوري");
    let karim = say(lang, "Karim Bouzid", "Karim Bouzid", "كريم بوزيد");
    let badge = |id: &str, name: &str, builtin: &str, icon: &str, rules: Value, people: u32| json!({ "id": id, "name": name, "builtin": builtin, "icon": icon, "rules": rules, "active": true, "early": true, "people": people, "silent": builtin == "came" });
    let mut came = badge(
        "b1",
        "Came to a workshop",
        "came",
        "bulb",
        rule("scan", "workshop", 1, false),
        214,
    );
    came["about"] = json!("Came to a Wameedh workshop and checked in.");
    let finalist = had(lang).pop().expect("the last one");
    serde_json::from_value(json!({
        "may": true,
        "badges": [
            came,
            badge("b2", "Regular", "regular", "check", rule("check_in", "any", 10, true), 61),
            badge("b3", "Certified", "certified", "certificate", rule("certificate", "any", 1, false), 128),
            badge("b4", "Helping hand", "helping", "people", rule("helped", "any", 1, false), 47),
            { "id": "b7", "name": finalist.name, "icon": "trophy", "picture": "p", "file": "roboko-final.png",
              "about": say(lang, "Given at Roboko 2026", "Donné à Roboko 2026", "مُنحت في Roboko 2026"), "by_hand": true, "active": true, "people": 4 }
        ],
        "waiting": [
            { "badge": "b2", "name": "Regular", "builtin": "regular", "person": "y", "who": yanis, "why": { "kind": "check_in", "n": 10, "year": true, "place": es }, "day": "2026-12-07" },
            { "badge": "b4", "name": "Helping hand", "builtin": "helping", "person": "l", "who": lina, "why": { "kind": "helped", "n": 1, "place": intro }, "day": "2026-11-14" },
            { "badge": "b3", "name": "Certified", "builtin": "certified", "person": "r", "who": rami, "why": { "kind": "certificate", "n": 1, "place": pcb }, "day": "2026-12-08" },
            { "badge": "b2", "name": "Regular", "builtin": "regular", "person": "h", "who": hana, "why": { "kind": "check_in", "n": 10, "year": true, "place": intro }, "day": "2026-12-06" },
            { "badge": "b3", "name": "Certified", "builtin": "certified", "person": "k", "who": karim, "why": { "kind": "certificate", "n": 1, "place": es }, "day": "2026-12-05" }
        ],
        "stars": { "mode": "suggest", "every": 100, "most": 3, "check_in": 5, "ticket": 15, "helped": 15, "more": [] },
        "due": [
            { "person": "r", "who": rami, "titles": [{ "id": "m", "name": "Media team", "builtin": "media_team" }], "step": "points:100", "points": 104, "line": 100, "day": "2026-12-08" },
            { "person": "l", "who": lina, "titles": [{ "id": "n", "name": "Mentor", "builtin": "mentor" }], "step": "points:200", "points": 201, "line": 200, "day": "2026-12-06" },
            { "person": "y", "who": yanis, "titles": [{ "id": "o", "name": "Member", "builtin": "member" }], "step": "points:100", "points": 100, "line": 100, "day": "2026-12-05" }
        ],
        "workshops": [{ "id": "w1", "name": es }, { "id": "w2", "name": pcb }]
    }))
    .expect("the sample")
}

fn found(lang: Lang) -> Vec<FoundPerson> {
    serde_json::from_value(json!([
        { "id": "r", "name": say(lang, "Rami Ziani", "Rami Ziani", "رامي زياني"), "title": "Media team", "builtin": "media_team" },
        { "id": "n", "name": say(lang, "Rania Belaid", "Rania Belaid", "رانية بلعيد"), "title": "Member", "builtin": "member" }
    ]))
    .expect("the sample")
}

pub fn framed(
    screen: impl Fn(bool) -> AnyView + Copy + Send + Sync + 'static,
    on: &'static str,
) -> impl IntoView {
    let pc = use_pc();
    view! {
        <Show when=move || pc.get() fallback=move || view! { <div class="edit-phone">{screen(true)}</div> }>
            <PcShell expanded=RwSignal::new(true)
                tools=Signal::stored(vec![Tool::People, Tool::WorkshopManagement, Tool::CheckIn, Tool::Media, Tool::Logistics])
                selected=RwSignal::new(on)>
                {screen(false)}
            </PcShell>
        </Show>
    }
}

#[component]
pub fn BadgesPreview(state: String) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let lang = ui.lang.get_untracked();
    provide_context(marks());
    let look = BadgesLook::new();
    let form = look.form;
    let mut all = admin(lang);
    let nothing = Callback::new(|()| ());
    let tab = match state.as_str() {
        "waiting" | "picked" | "confirmed" | "none" => "waiting",
        "rules" | "every" | "points" | "added" | "decide" | "addrule" => "rules",
        "due" | "stargiven" | "duenone" => "due",
        _ => "badges",
    };
    look.tab.set(tab.into());
    let regular = say(lang, "Regular", "Fidèle", "منتظم");
    match state.as_str() {
        "new" => form.fill(lang, None),
        "edit" | "saving" | "notsaved" => {
            form.fill(lang, Some(&all.badges[0]));
            form.saving.set(state == "saving");
            form.failed
                .set((state == "notsaved").then(|| "D-500".into()));
        }
        "noname" => {
            form.fill(lang, None);
            form.no_name.set(true);
        }
        "two" => {
            form.fill(lang, Some(&all.badges[1]));
            form.conditions.fill(&[
                all.badges[1].rules[0].clone(),
                all.badges[2].rules[0].clone(),
            ]);
        }
        "hand" => form.fill(lang, Some(&all.badges[4])),
        "toobig" | "sending" => {
            form.fill(lang, None);
            form.name.set(regular);
            form.mark.set("image".into());
            form.file.set(with(
                lang,
                "bdg-image-size",
                &[
                    ("name", "poster-final.png".into()),
                    (
                        "size",
                        crate::screens::badge_form::weight(lang, 9_000_000.0),
                    ),
                ],
            ));
            form.sending.set(if state == "toobig" {
                Sending::Failed("F-413".into())
            } else {
                Sending::Going(40)
            });
        }
        "give" | "holders" => {
            look.give(all.badges[4].clone());
            if state == "give" {
                look.finder.words.set(say(lang, "Ra", "Ra", "را"));
                let l = found(lang);
                look.to.set(vec![l[0].clone()]);
                look.finder.found.set(l);
            }
            look.holders.set(Some(if state == "give" {
                vec![]
            } else {
                vec![Holder {
                    id: "x".into(),
                    name: say(lang, "Amina Belkacem", "Amina Belkacem", "أمينة بلقاسم"),
                    day: "2026-05-03".into(),
                    by: Some(say(
                        lang,
                        "Abdallah Attia",
                        "Abdallah Attia",
                        "عبد الله عطية",
                    )),
                }]
            }));
        }
        "picked" => look.picked.set(
            all.waiting[..3]
                .iter()
                .map(|w| (w.badge.clone(), w.person.clone()))
                .collect(),
        ),
        "confirmed" => {
            let names: Vec<String> = all.waiting.drain(..2).map(|w| w.who).collect();
            look.said.set(Some(Said {
                text: confirmed(lang, &names),
                undo: Some(Undo::Badges("b".into())),
            }));
        }
        "none" => all.waiting.clear(),
        "every" => {
            look.number.set(Number::Every);
            look.typed.set("100".into());
            look.number_open.set(true);
        }
        "points" => {
            for (s, n) in look.points.iter().zip(["5", "15", "15"]) {
                s.set(n.into());
            }
            look.points_open.set(true);
        }
        "added" => {
            all.stars.more = vec![wameedh_supa::badges::Added {
                id: "r1".into(),
                rules: all.badges[3].rules.clone(),
            }];
        }
        "addrule" => look.rule_open.set(true),
        "decide" => all.stars.mode = "decide".into(),
        "stargiven" => {
            let d = all.due.remove(0);
            look.said.set(Some(Said {
                text: with(
                    lang,
                    "bdg-star-given",
                    &[("name", crate::screens::ticket_words::first_name(&d.who))],
                ),
                undo: Some(Undo::Star(d.person, d.step)),
            }));
        }
        "duenone" => all.due.clear(),
        "reads" => all.may = false,
        _ => {}
    }
    let offline = state == "offline";
    let st = RwSignal::new(match state.as_str() {
        "loading" => BadgesState::Loading,
        "error" => BadgesState::Error("D-503".into()),
        _ => BadgesState::Ready(all),
    });
    let acts = Acts {
        active: Callback::new(|_| ()),
        file: Callback::new(|_| ()),
        save: nothing,
        delete: nothing,
        decide: Callback::new(|_| ()),
        give: nothing,
        take: Callback::new(|_| ()),
        undo: Callback::new(|_| ()),
        rules: Callback::new(|_| ()),
        star: Callback::new(|_| ()),
        retry: nothing,
        back: nothing,
    };
    let screen = move |phone: bool| {
        view! {
            <BadgesPage state=st look=look acts=acts offline=Signal::stored(offline)
                loaded_at=Signal::stored(offline.then(|| "09:40".to_string())) this_year=2026 phone=phone />
        }
        .into_any()
    };
    framed(screen, "people")
}

#[component]
pub fn MyBadgesPreview(state: String) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let lang = ui.lang.get_untracked();
    provide_context(marks());
    let badges = had(lang);
    let opened = match state.as_str() {
        "one" => Some((badges[4].clone(), false)),
        "plain" => Some((badges[1].clone(), false)),
        _ => None,
    };
    let get: Vec<Had> = serde_json::from_value(json!([
        { "id": "g1", "name": "Regular", "builtin": "regular", "icon": "check", "rules": [{ "when": "check_in", "at": "any", "times": 10, "year": true }] },
        { "id": "g2", "name": "Helping hand", "builtin": "helping", "icon": "people", "rules": [{ "when": "helped", "at": "any", "times": 1 }] }
    ]))
    .expect("the sample");
    let ahead = (state == "ahead").then(|| (get[0].clone(), true));
    let few = matches!(state.as_str(), "ahead" | "some");
    let all = MyBadges {
        stars: if state == "empty" {
            vec![]
        } else {
            serde_json::from_value(json!([
                { "count": 1, "day": "2026-12-01", "by": say(lang, "Abdallah Attia", "Abdallah Attia", "عبد الله عطية") },
                { "count": 1, "day": "2026-11-09", "by": say(lang, "Imane Rahmani", "Imane Rahmani", "إيمان رحماني") }
            ]))
            .expect("the sample")
        },
        badges: match state.as_str() {
            "empty" => vec![],
            _ if few => badges
                .into_iter()
                .filter(|b| b.id != "b2" && b.id != "b4")
                .collect(),
            _ => badges,
        },
        get: if few || state == "empty" { get } else { vec![] },
    };
    let st = RwSignal::new(match state.as_str() {
        "loading" => MyBadgesState::Loading,
        "error" => MyBadgesState::Error("D-503".into()),
        _ => MyBadgesState::Ready(all),
    });
    let shown = RwSignal::new(opened.or(ahead));
    let offline = state == "offline";
    let nothing = Callback::new(|()| ());
    let screen = move |phone: bool| {
        view! {
            <MyBadgesPage state=st shown=shown offline=Signal::stored(offline)
                loaded_at=Signal::stored(offline.then(|| "09:40".to_string())) this_year=2026 phone=phone
                on_back=nothing on_retry=nothing />
        }
        .into_any()
    };
    framed(screen, "me")
}
