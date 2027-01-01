//! Debug addresses of our members' projects (P6.20, P6.21): Figma's four.

use leptos::prelude::*;
use wameedh_core::{ErrorCode, Lang};
use wameedh_supa::achievements::{Home, Mate, Page, Part, Row};
use wameedh_supa::session_content::Attached;
use wameedh_supa::text::{Block, Piece};

use super::achievements::{film, nothing, picture, shots};
use crate::app::Ui;
use crate::screens::achievement::{Acts, Look};
use crate::screens::achievement_form::{AchievementForm, FormActs, Note};
use crate::screens::member_work_form::{MemberWorkForm, Windows};
use crate::screens::member_works::{MemberWork, MemberWorks, WorksActs};
use crate::screens::video::Originals;
use crate::shared::load::Load;

fn of(lang: Lang, en: &str, fr: &str, ar: &str) -> String {
    match lang {
        Lang::En => en,
        Lang::Fr => fr,
        Lang::Ar => ar,
    }
    .to_string()
}

fn rows(lang: Lang) -> Vec<Row> {
    let all = [
        (
            of(
                lang,
                "A 3-phase inverter for a small electric kart",
                "Un onduleur triphasé pour un petit kart électrique",
                "عاكس ثلاثي الطور لكارت كهربائي صغير",
            ),
            vec![of(lang, "Rania Bouzid", "Rania Bouzid", "رانيا بوزيد")],
            "bachelor",
            "2026-01-01",
            "circuit",
        ),
        (
            of(
                lang,
                "Measuring heart rate with a PPG sensor and an STM32",
                "Mesurer le rythme cardiaque avec un capteur PPG et un STM32",
                "قياس نبض القلب بحساس PPG ومتحكم STM32",
            ),
            vec![of(lang, "Karim Lounis", "Karim Lounis", "كريم لونيس")],
            "bachelor",
            "2026-01-01",
            "3",
        ),
        (
            of(
                lang,
                "Nour, the line follower that won Roboko",
                "Nour, le suiveur de ligne qui a gagné Roboko",
                "نور، متتبع الخط الذي فاز بروبوكو",
            ),
            vec![
                of(lang, "Mehdi Saadi", "Mehdi Saadi", "مهدي سعدي"),
                of(lang, "Lina Haddad", "Lina Haddad", "لينا حداد"),
            ],
            "club",
            "2026-01-01",
            "14",
        ),
        (
            of(
                lang,
                "A Bluetooth glucose logger",
                "Un enregistreur de glycémie Bluetooth",
                "مسجل سكر الدم بالبلوتوث",
            ),
            vec![of(lang, "Sofiane Amrani", "Sofiane Amrani", "سفيان عمراني")],
            "bachelor",
            "2025-01-01",
            "13",
        ),
    ];
    all.into_iter()
        .enumerate()
        .map(|(n, (event, names, work, day, cover))| Row {
            id: format!("w{n}"),
            event,
            names,
            work: Some(work.into()),
            day: Some(day.into()),
            cover: Some(picture(cover)),
            draft: n == 3,
            ..Row::default()
        })
        .collect()
}

fn inverter(lang: Lang) -> Page {
    let piece = |words: String, b: bool| Piece {
        t: words,
        b,
        ..Piece::default()
    };
    let text = vec![Block::P {
        c: vec![
            piece(
                of(
                    lang,
                    "Rania designed and built the inverter that drives the kart’s motor from a 48 V battery, ",
                    "Rania a conçu et construit l’onduleur qui alimente le moteur du kart depuis une batterie de 48 V, ",
                    "صممت رانيا وبنت العاكس الذي يشغّل محرك الكارت من بطارية 48 فولت، ",
                ),
                false,
            ),
            piece(
                of(
                    lang,
                    "from the gate drivers",
                    "des circuits de commande",
                    "من دارات القيادة",
                ),
                true,
            ),
            piece(
                of(
                    lang,
                    " to the control code on a TI C2000.",
                    " au code de contrôle sur un TI C2000.",
                    " إلى كود التحكم على TI C2000.",
                ),
                false,
            ),
        ],
    }];
    let row = rows(lang).remove(0);
    Page {
        team: vec![Mate {
            id: Some("u".into()),
            name: row.names[0].clone(),
            part: None,
        }],
        row,
        covers: vec![picture("circuit")],
        moments: vec![picture("3"), film("14")],
        files: vec![
            Attached {
                file: Some("r".into()),
                name: Some("Report.pdf".into()),
                mime: Some("application/pdf".into()),
                size: Some(4_800_000),
                ..Attached::default()
            },
            Attached {
                link: Some("https://github.com/rbouzid/kart-inverter".into()),
                name: Some("rbouzid/kart-inverter".into()),
                ..Attached::default()
            },
        ],
        parts: vec![Part::Text {
            title: String::new(),
            body: text,
        }],
        ..Page::default()
    }
}

pub fn beside(state: &'static str, phone: bool) -> AnyView {
    let ui = expect_context::<Ui>();
    let lang = ui.lang.get_untracked();
    match state {
        s if s.starts_with("one") => return one(s, phone, lang),
        s if s.starts_with("form") => return form(s, phone, lang),
        _ => {}
    }
    let arranging = state.starts_with("arrange");
    let mut works = rows(lang);
    if state == "long" {
        works[0].event = "A 3-phase inverter for a small electric kart, with its battery, its charger and the telemetry on a phone".into();
        works[0].names = vec!["Meriem Ben Abderrahmane Talbi".into(), "Lina".into()];
        works[0].work = Some("Project of the international summer school in Algiers".into());
    }
    let shown = match state {
        "loading" => Load::Loading,
        "error" => Load::Error("D-503".into()),
        _ => Load::Ready(Home {
            edits: arranging || state == "power",
            works: if matches!(state, "empty" | "arrangeempty") {
                vec![]
            } else {
                works
            },
            ..Home::default()
        }),
    };
    let acts = WorksActs {
        back: nothing(),
        open: nothing(),
        arrange: nothing(),
        add: nothing(),
        write: nothing(),
        show: nothing(),
        order: nothing(),
        retry: nothing(),
    };
    let at = matches!(state, "offline" | "arrangeoffline").then(|| "10:12".to_string());
    let offline = at.is_some();
    let failed = (state == "arrangefailed").then(|| "D-500".to_string());
    view! {
        <MemberWorks state=Signal::stored(shown) arranging=Signal::stored(arranging) shots=shots() acts=acts phone=phone
            offline=Signal::stored(offline) loaded_at=Signal::stored(at) failed=Signal::stored(failed) note=ViewFn::from(|| ()) />
    }
    .into_any()
}

fn one(state: &'static str, phone: bool, lang: Lang) -> AnyView {
    let mut p = inverter(lang);
    match state {
        "onemine" => p.edits = true,
        "onehidden" => {
            p.edits = true;
            p.row.draft = true;
        }
        "oneteam" => {
            p.row = rows(lang).remove(2);
            p.team = p
                .row
                .names
                .iter()
                .map(|n| Mate {
                    id: Some("u".into()),
                    name: n.clone(),
                    part: None,
                })
                .collect();
            p.parts.push(Part::Fact {
                label: of(lang, "Weight", "Poids", "الوزن"),
                value: "412 g".into(),
            });
        }
        "onelittle" => {
            p = Page {
                row: Row {
                    names: vec![],
                    ..p.row
                },
                ..Page::default()
            }
        }
        _ => {}
    }
    let shown = match state {
        "onewaits" => Load::Loading,
        "onegone" => Load::Error("W-404".into()),
        "oneerror" => Load::Error("D-503".into()),
        _ => Load::Ready(p),
    };
    let acts = Acts {
        back: nothing(),
        retry: nothing(),
        edit: nothing(),
        share: nothing(),
        present: nothing(),
        person: Signal::stored(Some(nothing())),
        file: nothing(),
        task: nothing(),
    };
    let originals = Originals {
        url: Callback::new(|(_, then): (String, Callback<Result<String, ErrorCode>>)| {
            then.run(Err(ErrorCode::D503));
        }),
    };
    let at = (state == "oneoffline").then(|| "10:12".to_string());
    let offline = at.is_some();
    view! {
        <MemberWork state=Signal::stored(shown) look=Look::new() shots=shots() originals=originals acts=acts phone=phone
            offline=Signal::stored(offline) loaded_at=Signal::stored(at) />
    }
    .into_any()
}

fn form(state: &'static str, phone: bool, lang: Lang) -> AnyView {
    let form = AchievementForm::new();
    let mut p = inverter(lang);
    if state == "formteam" {
        p.team.push(Mate {
            name: of(lang, "Lina Haddad", "Lina Haddad", "لينا حداد"),
            ..Mate::default()
        });
    }
    if matches!(state, "formnew" | "formnoname") {
        form.add_work();
    } else {
        form.edit(&p);
    }
    let over = Windows::new();
    match state {
        "formnoname" => form.tried.set(true),
        "formsaving" => form.saving.set(Some(true)),
        "formnotsaved" => form.note.set(Some(Note::NotSaved("D-500".into()))),
        "formdelete" => form.delete_open.set(true),
        "formteam" => over.people.set(true),
        "formpictures" => over.pictures.set(true),
        "formfiles" => over.files.set(true),
        "formparts" => over.parts.set(true),
        _ => {}
    }
    let acts = FormActs {
        save: nothing(),
        back: nothing(),
        send: nothing(),
        send_poster: nothing(),
        attach: nothing(),
        choices: nothing(),
        ask: nothing(),
        delete: nothing(),
    };
    view! {
        <MemberWorkForm form=form over=over phone=phone shots=shots() year=2026 offline=Signal::stored(state == "formoffline") acts=acts />
    }
    .into_any()
}
