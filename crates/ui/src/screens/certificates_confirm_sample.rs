//! `#cc-*`: P4.02 and P4.04 with Figma's Embedded Systems (106:774, 113:13047, 114:8093).

use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::given::{
    Attended, Certificate, Certificates, CountedTask, Member, Shown, SignedOff, Standing, Status,
    TaskStands, WorkshopSession,
};
use wameedh_supa::people::FoundPerson;

use super::certificate_person::PersonActs;
use super::certificates_confirm::{Acts, CertificatesConfirm, Look, Told, Whose};
use crate::app::Ui;
use crate::shared::load::Load;

pub fn all(lang: Lang) -> Certificates {
    let ar = lang == Lang::Ar;
    let n = |en: &str, name: &str| if ar { name } else { en }.to_string();
    let about = "Embedded Systems";
    let came = |marks: &[(&str, Status, &str)]| {
        marks
            .iter()
            .map(|(s, status, x)| {
                let present = *status == Status::Present;
                let a = Attended {
                    status: Some(*status),
                    time: present.then(|| x.to_string()),
                    reason: (!present && !x.is_empty()).then(|| x.to_string()),
                };
                (s.to_string(), a)
            })
            .collect()
    };
    let one = |i: usize, name: &str, state: Standing| Certificate {
        id: format!("c{i}"),
        code: format!("W-2026-{:04}", 140 + i),
        person: Some(format!("p{i}")),
        side: "attendee".into(),
        role: "attendee".into(),
        state,
        auto: true,
        student_id: Some(format!("2023312077{:02}", 10 + i)),
        now: Shown {
            name: name.into(),
            about: about.into(),
            month: "2026-12".into(),
            role: "attendee".into(),
            president: Some("Yacine Ouali".into()),
            ..Shown::default()
        },
        made: "2026-12-13T17:00".into(),
        profile_name: Some(name.into()),
        attendance: came(&[
            ("s1", Status::Present, "13:56"),
            ("s2", Status::Present, "13:58"),
            ("s3", Status::Present, "14:01"),
        ]),
        ..Certificate::default()
    };
    let reason = n("exam rescheduled", "تغير موعد الامتحان");
    let mut list = vec![
        one(1, "Amina Belkacem", Standing::ToConfirm),
        Certificate {
            attendance: came(&[
                ("s1", Status::Present, "14:10"),
                ("s2", Status::Absent, ""),
                ("s3", Status::Absent, ""),
            ]),
            ..one(3, "Karim Ait Ali", Standing::ToConfirm)
        },
        Certificate {
            attendance: came(&[
                ("s1", Status::Present, "13:58"),
                ("s2", Status::Justified, &reason),
                ("s3", Status::Present, "14:03"),
            ]),
            ..one(2, "Sara Meziane", Standing::ToConfirm)
        },
        one(
            4,
            "Abderrahmane Benmohamed-Bouzid El Hachemi",
            Standing::ToConfirm,
        ),
        one(5, "Imane Cherif", Standing::ToConfirm),
        Certificate {
            decided: Some("2026-12-14T10:12".into()),
            decided_by: Some("Lina Kaci".into()),
            ..one(6, "Mahdi Haddad", Standing::Held)
        },
        Certificate {
            decided: Some("2026-12-14T10:12".into()),
            decided_by: Some("Lina Kaci".into()),
            ..one(7, "Nour Hamidi", Standing::Confirmed)
        },
        Certificate {
            decided: Some("2026-12-14T10:12".into()),
            decided_by: Some("Lina Kaci".into()),
            changed: true,
            profile_name: Some("Rayan Boudiaf".into()),
            ..one(8, "Rayane Boudiaf", Standing::Confirmed)
        },
        Certificate {
            decided: Some("2026-12-15T09:30".into()),
            decided_by: Some("Lina Kaci".into()),
            reason: Some(n("Added twice", "أضيفت مرتين")),
            ..one(9, "Walid Saadi", Standing::Withdrawn)
        },
    ];
    // Amina, Karim, Sara, Abderrahmane and Imane: which tasks are done, and who is signed off.
    for (i, c) in list.iter_mut().enumerate() {
        let missing: &[u32] = match i {
            1 => &[1, 2, 3, 4],
            3 => &[],
            _ => &[3],
        };
        c.tasks = (1..=4)
            .map(|k| {
                let state = if missing.contains(&k) {
                    "closed"
                } else {
                    "done"
                };
                let team = (k == 4).then(|| n("team 4", "الفريق 4"));
                let state = state.to_string();
                (format!("k{k}"), TaskStands { state, team })
            })
            .collect();
        c.signed = (i != 1 && i != 4).then(|| SignedOff {
            by: Some("Meriem Toumi".into()),
            mentor: true,
        });
    }
    let team = [
        ("Lina Kaci", "organiser", "helped organise"),
        ("Yacine Ouali", "instructor", "taught"),
        ("Meriem Toumi", "mentor", "mentored a team in"),
        ("Samy Ferhat", "volunteer", "volunteered at"),
        ("Nassim Belaid", "speaker", "gave a talk at"),
    ];
    for (i, (name, role, did)) in team.iter().enumerate() {
        let mut c = one(20 + i, name, Standing::ToConfirm);
        c.side = "organiser".into();
        c.role = role.to_string();
        c.now.role = role.to_string();
        c.now.line = Some(format!("{did} {about}, December 2026"));
        c.attendance.clear();
        c.tasks.clear();
        c.signed = None;
        if *role == "speaker" {
            c.auto = false;
            c.person = None;
            c.profile_name = None;
            c.made_by = Some("Lina Kaci".into());
            c.reason = Some(n(
                "Gave the talk on low-power design in session 3",
                "قدم محاضرة التصميم منخفض الطاقة في الحصة 3",
            ));
        }
        list.push(c);
    }
    let session = |id: &str, day: &str| WorkshopSession {
        id: id.into(),
        day: Some(day.into()),
        ..WorkshopSession::default()
    };
    Certificates {
        teams: 0,
        id: "embedded".into(),
        name: match lang {
            Lang::En => "Embedded Systems",
            Lang::Fr => "Systèmes embarqués",
            Lang::Ar => "الأنظمة المدمجة",
        }
        .into(),
        may_edit: true,
        may_create: true,
        may_confirm: true,
        may_withdraw: true,
        ends: Some("2026-12-13".into()),
        made: Some("2026-12-13".into()),
        sessions: vec![
            session("s1", "2026-12-08"),
            session("s2", "2026-12-10"),
            session("s3", "2026-12-13"),
        ],
        tasks: (1..=4)
            .map(|i| CountedTask {
                id: format!("k{i}"),
                title: if i == 4 {
                    n("Final project", "المشروع النهائي")
                } else {
                    String::new()
                },
                number: (i < 4).then_some(i),
            })
            .collect(),
        signs: true,
        certificates: list,
    }
}

/// Figma's three teams (119:21588).
fn teams() -> Vec<Certificate> {
    let one = |i: u32, name: &str, line: &str, who: &[(&str, &str)]| Certificate {
        id: format!("t{i}"),
        code: format!("W-2027-{:04}", 30 + i),
        side: "attendee".into(),
        role: "team".into(),
        now: Shown {
            name: name.into(),
            line: Some(line.into()),
            about: "Robotics contest".into(),
            month: "2027-03".into(),
            role: "team".into(),
            president: Some("Yacine Ouali".into()),
            members: who
                .iter()
                .map(|(name, n)| Member {
                    name: name.to_string(),
                    student_id: Some(n.to_string()),
                })
                .collect(),
            ..Shown::default()
        },
        made: "2027-03-20T17:00".into(),
        made_by: Some("Lina Kaci".into()),
        ..Certificate::default()
    };
    let x = "202331201935";
    vec![
        one(
            1,
            "Team Ohm",
            "won first place in the Robotics contest, March 2027",
            &[
                ("Yanis Amrani", "202331204410"),
                ("Lydia Ferhat", "202431208872"),
                ("Sofiane Kaci", x),
            ],
        ),
        one(
            2,
            "Team Volta",
            "won second place in the Robotics contest, March 2027",
            &[
                ("Imane Cherif", x),
                ("Karim Ait Ali", x),
                ("Rayan Boudiaf", x),
            ],
        ),
        one(
            3,
            "Team Kelvin",
            "took part in the Robotics contest, March 2027",
            &[
                ("Nour Hamidi", x),
                ("Mahdi Haddad", x),
                ("Walid Saadi", x),
                ("Sara Meziane", x),
            ],
        ),
    ]
}

pub fn person_acts() -> PersonActs {
    PersonActs {
        on_decide: Callback::new(|_| ()),
        on_again: Callback::new(|_| ()),
        on_pdf: Callback::new(|_| ()),
        on_picture: Callback::new(|_| ()),
        on_fit: Callback::new(|_| ()),
        on_edit: Callback::new(|_| ()),
        on_check: Callback::new(|_| ()),
    }
}

#[component]
pub fn Preview(state: String) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let look = Look::new();
    let mut a = all(ui.lang.get_untracked());
    let told = |key: &'static str, n: usize, name: &str| {
        Some(Told {
            key,
            n,
            name: name.into(),
            ..Told::default()
        })
    };
    let find = |id: &str| a.certificates.iter().find(|c| c.id == id).cloned();
    match state.as_str() {
        "one" => look.picked.set(Some("c2".into())),
        "held" => look.view.set(Standing::Held),
        "confirmed" => look.view.set(Standing::Confirmed),
        "changed" | "withdraw" => {
            look.view.set(Standing::Confirmed);
            look.picked.set(Some("c8".into()));
            if state == "withdraw" {
                look.withdraw.show("c8".into(), "Rayane Boudiaf".into());
            }
        }
        "select" => look.selecting.set(true),
        "confirming" => look.busy.set(Some(Standing::Confirmed)),
        "done" => look.done.set(told("cc-done-confirmed", 18, "")),
        "notconfirmed" => look.failed("cc-not-confirmed", "D-500".into()),
        "pdfs" => look.zipping.set(Some((7, 14))),
        "organisers" => look.whose.set(Whose::Organisers),
        "organisersdone" => {
            look.whose.set(Whose::Organisers);
            look.done.set(told("cc-done-organisers", 4, ""));
        }
        "nobody" => {
            look.whose.set(Whose::Organisers);
            a.certificates.retain(|c| !c.of_organiser());
        }
        "teams" | "noteams" | "team" => {
            look.whose.set(Whose::Teams);
            a.name = "Robotics contest".into();
            if state == "noteams" {
                a.teams = 3;
            } else {
                a.certificates.extend(teams());
                look.flipped.update(|f| {
                    f.insert("t3".into());
                });
            }
            if state == "team" {
                look.picked.set(Some("t1".into()));
            }
        }
        "nothing" => {
            a.certificates.clear();
            a.made = None;
        }
        "readonly" | "confirmonly" => {
            (a.may_edit, a.may_create, a.may_withdraw) = (false, false, false);
            a.may_confirm = state == "confirmonly";
        }
        "add" | "addno" | "addalready" => {
            look.add.show();
            look.add.role.set("speaker".into());
            if state == "addno" {
                look.add.account.set("no".into());
                look.add.name.set("Karima Laib".into());
                look.add.email.set("karima.laib@example.com".into());
            } else {
                let who = if state == "add" { None } else { find("c1") };
                look.add.person.set(Some(FoundPerson {
                    id: who.as_ref().map_or("x".into(), |_| "p1".into()),
                    name: who.map_or("Nassim Belaid".into(), |c| c.now.name),
                    username: Some("nassim.b".into()),
                    ..Default::default()
                }));
            }
            look.add
                .reason
                .set("Gave the talk on low-power design in session 3".into());
            request_animation_frame(move || {
                let _ = look
                    .add
                    .line
                    .try_set("gave a talk at Embedded Systems, December 2026".into());
            });
        }
        _ => {}
    }
    let now = RwSignal::new(match state.as_str() {
        "loading" => Load::Loading,
        "error" => Load::Error("D-503".into()),
        _ => Load::Ready(a),
    });
    let nothing = Callback::new(|_: ()| ());
    let acts = Acts {
        person: person_acts(),
        on_withdraw: nothing,
        on_add: Callback::new(|_| ()),
        on_all: nothing,
        on_teams: nothing,
        on_retry: nothing,
        on_back: nothing,
    };
    let offline = state == "offline";
    super::door::sample::framed("workshop-management", move |phone| {
        view! {
            <CertificatesConfirm state=now.into() look=look acts=acts offline=Signal::stored(offline)
                loaded_at=Signal::stored(offline.then(|| "09:40".to_string())) phone=phone />
        }
        .into_any()
    })
}
