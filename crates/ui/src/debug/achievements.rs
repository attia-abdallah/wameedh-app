//! Debug addresses of the achievements (P6.03 to P6.05): Figma's six results, and Roboko 2026
//! with its team, its moments and its files.

use leptos::prelude::*;
use wameedh_core::date::Day;
use wameedh_core::{ErrorCode, Lang};
use wameedh_supa::achievements::{
    Album, Asked, Choices, Home, Mate, Other, Page, Part, Poster, Row, Shot,
};
use wameedh_supa::session_content::Attached;
use wameedh_supa::text::{Block, Piece};

use crate::app::Ui;
use crate::screens::achievement::{Achievement, Acts, Look};
use crate::screens::achievement_form::{
    AchievementForm, AchievementFormPage, FormActs, Note, Sent, ShotRow,
};
use crate::screens::achievements::{Achievements, ListActs, Present, Shots};
use crate::screens::media::debug_thumbs;
use crate::screens::session_files::Going;
use crate::screens::task_words::say;
use crate::screens::video::Originals;
use crate::shared::load::Load;

pub fn nothing<T: 'static>() -> Callback<T> {
    Callback::new(|_| ())
}

pub fn picture(n: &str) -> Shot {
    Shot {
        item: Some(n.into()),
        kind: "picture".into(),
        by: Some("Rania Saidi".into()),
        ..Shot::default()
    }
}

pub fn film(n: &str) -> Shot {
    Shot {
        kind: "video".into(),
        seconds: Some(48),
        ..picture(n)
    }
}

/// The six results of 187:31277.
pub fn rows(lang: Lang) -> Vec<Row> {
    let of = |en: &str, fr: &str, ar: &str| match lang {
        Lang::En => en.to_string(),
        Lang::Fr => fr.to_string(),
        Lang::Ar => ar.to_string(),
    };
    let first = of("1st place", "1re place", "المركز الأول");
    let all = [
        ("Roboko 2026", first.clone(), "2026-11-21", Some("16")),
        (
            "Roboko 2025",
            of("3rd place", "3e place", "المركز الثالث"),
            "2025-11-22",
            Some("14"),
        ),
        (
            "IEEE Xtreme 18.0",
            of("2nd in Algeria", "2e en Algérie", "الثاني في الجزائر"),
            "2025-10-25",
            None,
        ),
        (
            "ART 2025",
            of(
                "Best design award",
                "Prix du meilleur design",
                "جائزة أفضل تصميم",
            ),
            "2025-05-10",
            None,
        ),
        ("C Hackathon 2024", first, "2024-12-07", None),
        (
            "Roboko 2024",
            of("Finalist", "Finaliste", "في النهائي"),
            "2024-11-23",
            None,
        ),
    ];
    all.into_iter()
        .enumerate()
        .map(|(k, (event, result, day, cover))| Row {
            id: format!("r{k}"),
            event: event.into(),
            result: Some(result),
            day: Some(day.into()),
            cover: cover.map(picture),
            project: (k == 0).then(|| project(lang)),
            names: if k == 0 {
                team(lang).into_iter().map(|m| m.name).collect()
            } else {
                vec![]
            },
            ..Row::default()
        })
        .collect()
}

fn project(lang: Lang) -> String {
    match lang {
        Lang::En => "Line follower Nour",
        Lang::Fr => "Suiveur de ligne Nour",
        Lang::Ar => "متتبع الخط نور",
    }
    .into()
}

fn team(lang: Lang) -> Vec<Mate> {
    [
        (
            "Mehdi Saadi",
            "مهدي سعدي",
            "Captain, code",
            "Capitaine, code",
            "القائد، البرمجة",
        ),
        (
            "Lina Haddad",
            "لينا حداد",
            "Electronics",
            "Électronique",
            "الإلكترونيات",
        ),
        (
            "Yanis Amrani",
            "يانيس عمراني",
            "Mechanics",
            "Mécanique",
            "الميكانيك",
        ),
        ("Sara Meziane", "سارة مزيان", "Testing", "Tests", "الاختبار"),
    ]
    .into_iter()
    .enumerate()
    .map(|(k, (name, ar, en, fr, part_ar))| Mate {
        id: Some(format!("p{k}")),
        name: if lang == Lang::Ar { ar } else { name }.into(),
        part: Some(
            match lang {
                Lang::En => en,
                Lang::Fr => fr,
                Lang::Ar => part_ar,
            }
            .into(),
        ),
    })
    .collect()
}

fn story(lang: Lang) -> Part {
    let t = match lang {
        Lang::En => {
            "We built Nour in five weeks, between exams. The first version fell off the track on every turn; the second used a PID loop Lina tuned on the club’s only oscilloscope at 2 a.m. the night before. On the day, 38 teams ran."
        }
        Lang::Fr => {
            "Nous avons construit Nour en cinq semaines, entre les examens. La première version sortait de la piste à chaque virage ; la seconde utilisait une boucle PID que Lina a réglée sur le seul oscilloscope du club, à 2 h du matin la veille. Le jour J, 38 équipes ont couru."
        }
        Lang::Ar => {
            "بنينا نور في خمسة أسابيع، بين الامتحانات. كانت النسخة الأولى تخرج عن المسار في كل منعطف؛ واستعملت الثانية حلقة PID ضبطتها لينا على راسم الإشارة الوحيد في النادي، في الثانية صباحًا ليلة المسابقة. في ذلك اليوم شارك 38 فريقًا."
        }
    };
    Part::Text {
        title: String::new(),
        body: vec![Block::P {
            c: vec![Piece {
                t: t.into(),
                ..Piece::default()
            }],
        }],
    }
}

fn roboko(lang: Lang) -> Page {
    let of = |en: &str, fr: &str, ar: &str| {
        Some(
            match lang {
                Lang::En => en,
                Lang::Fr => fr,
                Lang::Ar => ar,
            }
            .to_string(),
        )
    };
    let caption = of(
        "Nour on the second lap",
        "Nour au deuxième tour",
        "نور في اللفة الثانية",
    );
    let places = ["14", "4", "17", "13", "2", "18"];
    let moments = (0..24).map(|k| {
        let n = places[k % places.len()];
        let n = if k < places.len() {
            n.to_string()
        } else {
            format!("{n}.m{k}")
        };
        Shot {
            caption: (k == 0).then(|| caption.clone()).flatten(),
            ..if k == 2 { film(&n) } else { picture(&n) }
        }
    });
    let file = |name: &str, mime: &str, size: u64| Attached {
        file: Some(name.into()),
        name: Some(name.into()),
        mime: Some(mime.into()),
        size: Some(size),
        ..Attached::default()
    };
    Page {
        row: rows(lang).remove(0),
        location: of(
            "ENP Algiers",
            "ENP Alger",
            "المدرسة الوطنية المتعددة التقنيات",
        ),
        strong: of(
            "38 teams from 14 universities. Nour followed the black line in 41.2 s, two seconds ahead of the next robot.",
            "38 équipes de 14 universités. Nour a suivi la ligne noire en 41,2 s, deux secondes devant le robot suivant.",
            "38 فريقًا من 14 جامعة. تبع نور الخط الأسود في 41,2 ثانية، متقدمًا بثانيتين على الروبوت التالي.",
        ),
        about: of(
            "The national robotics competition for university students, held every November at ENP Algiers.",
            "La compétition nationale de robotique des étudiants, chaque novembre à l’ENP d’Alger.",
            "المسابقة الوطنية للروبوتيك لطلبة الجامعات، تُقام كل نوفمبر في المدرسة الوطنية المتعددة التقنيات بالجزائر.",
        ),
        repository: Some("https://github.com/wameedh/nour".into()),
        covers: vec![picture("16"), film("14.c"), picture("13.c")],
        moments: moments.collect(),
        files: vec![
            file("Schematic and PCB.pdf", "application/pdf", 2_400_000),
            file("Final run.mp4", "video/mp4", 86_000_000),
        ],
        parts: vec![story(lang)],
        team: team(lang),
        others: rows(lang)
            .into_iter()
            .filter(|r| r.event.starts_with("Roboko"))
            .zip([2026, 2025, 2024])
            .map(|(r, year)| Other {
                id: r.id,
                result: r.result.unwrap_or_default(),
                year,
            })
            .collect(),
        ..Page::default()
    }
}

fn asked() -> Asked {
    Asked {
        task: "t".into(),
        on: "2026-12-08".into(),
        mine: true,
    }
}

fn poster() -> Poster {
    Poster {
        file: "p".into(),
        name: "roboko-poster.png".into(),
        mime: "image/png".into(),
        size: 4_200_000,
    }
}

pub fn shots() -> Shots {
    let of = || {
        let t = debug_thumbs();
        // The poster, and a picture sent here.
        if let Some(u) = crate::screens::public_profile::bytes_url(include_bytes!(
            "../../assets/debug-media/16.jpg"
        )) {
            t.urls.update(|m| {
                m.insert("file:p".into(), u);
            });
        }
        t
    };
    Shots {
        small: of(),
        large: of(),
    }
}

/// The editor takes the whole page on PC.
pub fn alone(state: &str) -> bool {
    state.starts_with("form")
}

pub fn beside(state: &'static str, phone: bool) -> AnyView {
    let ui = expect_context::<Ui>();
    let lang = ui.lang.get_untracked();
    if alone(state) {
        return form(state, phone);
    }
    let shots = shots();
    let on = RwSignal::new(true);
    let of = match state {
        "one" | "mine" | "about" | "artwork" | "draft" | "waits" | "gone" | "oneerror"
        | "nofiles" | "onlycover" | "covervideo" | "moment" | "asked" | "oneoffline" | "whole" => {
            return one(state, phone, shots);
        }
        "present" => 0,
        "presentnext" => 1,
        "loading" => return list(Load::Loading, None, phone, shots),
        "error" => return list(Load::Error("D-503".into()), None, phone, shots),
        _ => {
            let mut results = rows(lang);
            match state {
                "empty" => results.clear(),
                "long" => {
                    results[0].event = "The national line follower competition of the universities of the centre, Roboko 2026".into();
                    results[0].result =
                        Some("1st place and the jury’s special mention for the electronics".into());
                }
                "power" => results.insert(
                    0,
                    Row {
                        id: "d".into(),
                        event: "ART 2026".into(),
                        day: Some("2026-12-05".into()),
                        draft: true,
                        ..Row::default()
                    },
                ),
                _ => {}
            }
            let home = Home {
                edits: state == "power",
                results,
                ..Home::default()
            };
            let at = (state == "offline").then(|| "10:12".to_string());
            return list(Load::Ready(home), at, phone, shots);
        }
    };
    let at = RwSignal::new(of);
    view! { <leptos::portal::Portal><Present rows=Signal::stored(rows(lang)) at=at shots=shots open=on /></leptos::portal::Portal> }
        .into_any()
}

fn list(state: Load<Home>, at: Option<String>, phone: bool, shots: Shots) -> AnyView {
    let acts = ListActs {
        back: nothing(),
        open: nothing(),
        present: nothing(),
        add: nothing(),
        retry: nothing(),
    };
    let offline = at.is_some();
    view! {
        <Achievements state=Signal::stored(state) shots=shots acts=acts phone=phone offline=Signal::stored(offline)
            loaded_at=Signal::stored(at) note=ViewFn::from(|| ()) />
    }
    .into_any()
}

fn one(state: &'static str, phone: bool, shots: Shots) -> AnyView {
    let ui = expect_context::<Ui>();
    let mut p = roboko(ui.lang.get_untracked());
    p.edits = matches!(state, "mine" | "draft" | "asked");
    let look = Look::new();
    match state {
        "about" => look.about.set(true),
        "moment" => {
            look.at.set(3);
            look.moment.set(true);
        }
        "whole" => look.full.set(true),
        "artwork" => p.row.poster = Some(poster()),
        "draft" => p.row.draft = true,
        "nofiles" => p.files.clear(),
        "covervideo" => p.covers.rotate_left(1),
        "asked" => {
            p.asked = Some(asked());
            p.moments.clear();
        }
        "onlycover" => {
            p = Page {
                row: p.row,
                location: p.location,
                strong: p.strong,
                covers: vec![picture("16")],
                ..Page::default()
            }
        }
        _ => {}
    }
    let shown = match state {
        "waits" => Load::Loading,
        "gone" => Load::Error("W-404".into()),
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
        <Achievement state=Signal::stored(shown) look=look shots=shots originals=originals acts=acts phone=phone
            offline=Signal::stored(offline) loaded_at=Signal::stored(at) />
    }
    .into_any()
}

fn choices() -> Choices {
    let albums = [
        ("a1", "Roboko 2026"),
        ("a2", "Arduino, from zero"),
        ("a3", "Open day"),
    ];
    let items = (0..9).map(|k| {
        let n = ["16", "14", "4", "17", "13", "2", "18", "11", "3"][k];
        let v = serde_json::json!({
            "id": n, "kind": if k == 1 { "video" } else { "picture" }, "seconds": if k == 1 { Some(48) } else { None },
            "album": "a1", "rating": if k < 6 { "A" } else { "C" }
        });
        serde_json::from_value(v).ok()
    });
    Choices {
        albums: albums
            .into_iter()
            .map(|(id, name)| Album {
                id: id.into(),
                name: name.into(),
            })
            .collect(),
        items: items.flatten().collect(),
    }
}

fn form(state: &'static str, phone: bool) -> AnyView {
    let ui = expect_context::<Ui>();
    let lang = ui.lang.get_untracked();
    let form = AchievementForm::new();
    let mut p = roboko(lang);
    p.edits = true;
    p.covers.truncate(2);
    for s in p.covers.iter_mut().chain(&mut p.moments) {
        s.album = Some("Roboko 2026".into());
    }
    p.moments.truncate(6);
    p.parts.clear();
    p.row.draft = true;
    let Some(today) = Day::parse("2026-12-08") else {
        return ().into_any();
    };
    match state {
        "formasked" => p.asked = Some(asked()),
        "formposter" => p.row.poster = Some(poster()),
        "formfact" => {
            p.parts = vec![
                Part::Fact {
                    label: "Prize".into(),
                    value: "120 000 DA and a trophy".into(),
                },
                story(lang),
            ]
        }
        "formpublished" => p.row.draft = false,
        _ => {}
    }
    if matches!(state, "formnew" | "formnoname") {
        form.add();
    } else {
        form.edit(&p);
    }
    let wrong = |words: String| Some(Note::Wrong(words));
    match state {
        "formnoname" => form.tried.set(true),
        "formartwork" => form.custom.set(true),
        "formkind" => {
            form.custom.set(true);
            form.note.set(wrong(say(
                lang,
                "ach-poster-kind",
                [("name", "poster.ai".into())],
            )));
        }
        "formbig" => {
            form.custom.set(true);
            let (size, limit) = (72_000_000, 50_000_000);
            let of = |n| crate::screens::upload_media::size_text(lang, n, true);
            let (size, limit) = (of(size), of(limit));
            let with = [
                ("name", "poster.png".into()),
                ("size", size),
                ("limit", limit),
            ];
            form.note.set(wrong(say(lang, "ach-poster-big", with)));
        }
        "formgoing" => {
            form.custom.set(true);
            form.poster_going.set(Some(Sent {
                name: "poster.png".into(),
                sent: 18_000_000,
                of: 31_000_000,
            }));
        }
        "formstopped" => {
            form.custom.set(true);
            let with = [("code", "F-500".into())];
            form.note.set(wrong(say(lang, "ach-poster-stopped", with)));
        }
        "formsaving" => form.saving.set(Some(true)),
        "formpublished" => form.note.set(Some(Note::Published)),
        "formnotpublished" => form.note.set(Some(Note::NotPublished("D-500".into()))),
        "formdelete" => form.delete_open.set(true),
        "formmedia" => form.moments.update(|v| {
            v.push(ShotRow {
                key: 900,
                of: picture("3"),
                going: Going::Sending(40),
            });
        }),
        "formask" => {
            form.ask_what.set(match lang {
                Lang::En => "The podium, the final run and one with the whole team".into(),
                Lang::Fr => "Le podium, la course finale et une avec toute l’équipe".into(),
                Lang::Ar => "المنصة، والجولة الأخيرة، وصورة مع الفريق كله".into(),
            });
            form.ask_day.set("2026-12-12".into());
            form.ask_open.set(true);
        }
        "formchoose" | "formnochoice" => {
            form.choices.set(Load::Ready(if state == "formchoose" {
                choices()
            } else {
                Choices::default()
            }));
            form.moments.set(vec![]);
            form.choose(crate::screens::achievement_form::Spot::Moment);
        }
        "formpicture" => form
            .shot
            .set(form.moments.with_untracked(|v| v.first().map(|r| r.key))),
        "formperson" => form.mate.set(Some(1)),
        "formfind" => form.finder.words.set("Amine Kaci".into()),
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
    // What is under the fold scrolls to the top of the picture.
    let to = match state {
        "formartwork" | "formposter" | "formkind" | "formbig" | "formgoing" | "formstopped" => {
            ".ach-options"
        }
        "formmedia" | "formasked" => ".ach-cover-wall",
        "formfact" => ".ach-fact-row",
        "formparts" => ".ach-add-part",
        "formfind" => ".ach-find",
        _ => "",
    };
    if !to.is_empty() {
        set_timeout(
            move || {
                if let Some(e) = document().query_selector(to).ok().flatten() {
                    e.scroll_into_view();
                }
            },
            std::time::Duration::from_millis(400),
        );
    }
    let start = (state == "formparts").then_some("parts");
    view! {
        <AchievementFormPage form=form phone=phone shots=shots() today=today catalogue=Signal::stored(Default::default())
            offline=Signal::stored(state == "formoffline") acts=acts start=start />
    }
    .into_any()
}
