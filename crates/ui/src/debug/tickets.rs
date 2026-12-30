//! Debug addresses of Tasks and tickets: Figma's tickets (278:31188, 279:31972), on Tue 8 Dec
//! 2026, and every state of the list, the ticket, the form, Club tickets and the rules.

use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::people::FoundPerson;
use wameedh_supa::tasks::*;
use wameedh_supa::text::{Block, Piece};

use crate::app::Ui;
use crate::screens::contact_form::Sent;
use crate::screens::shell::{PcShell, Tool, use_pc};
use crate::screens::ticket::{self, Talk, Ticket, TicketState};
use crate::screens::ticket_form::{Form, Known, TicketForm};
use crate::screens::ticket_rules::{RulesState, TicketRules, Ticks};
use crate::screens::tickets_list::{Acts, ClubState, FormPage, ListsState, Look, Tickets, View};
use crate::shared::load::Load;

const TODAY: Day = Day {
    year: 2026,
    month: 12,
    day: 8,
};

struct Words(Lang);

impl Words {
    fn n(&self, en: &str, fr: &str, ar: &str) -> String {
        match self.0 {
            Lang::En => en,
            Lang::Fr => fr,
            Lang::Ar => ar,
        }
        .into()
    }
    fn who(&self, id: &str) -> Who {
        let name = match id {
            "me" => self.n("Amina Belkacem", "Amina Belkacem", "أمينة بلقاسم"),
            "abdallah" => self.n("Abdallah Attia", "Abdallah Attia", "عبد الله عطية"),
            "ayoub" => self.n("Ayoub Bensalem", "Ayoub Bensalem", "أيوب بن سالم"),
            "sofiane" => self.n("Sofiane Amrani", "Sofiane Amrani", "سفيان عمراني"),
            "nour" => self.n("Nour Hamidi", "Nour Hamidi", "نور حميدي"),
            "lina" => self.n("Lina Saadi", "Lina Saadi", "لينا سعدي"),
            "rami" => self.n("Rami Ziani", "Rami Ziani", "رامي زياني"),
            _ => self.n("Yasmine Kaci", "Yasmine Kaci", "ياسمين قاسي"),
        };
        Who {
            id: id.into(),
            name,
        }
    }
    fn to(&self, id: &str) -> To {
        let title = |b: &str, name: &str| To {
            title: Some(b.into()),
            name: name.into(),
            builtin: Some(b.into()),
            ..To::default()
        };
        match id {
            "media" => title("media_team", "Media team"),
            "secretary" => title("secretary", "Secretary"),
            "projects" => title("head_of_projects", "Head of projects"),
            "sponsoring" => title("sponsoring", "Sponsoring"),
            "logistics" => title("logistics", "Logistics"),
            "president" => title("president", "President"),
            _ => {
                let w = self.who(id);
                To {
                    id: Some(w.id),
                    name: w.name,
                    ..To::default()
                }
            }
        }
    }
    fn says(&self, by: &str, body: String, day: &str, time: &str) -> Entry {
        Entry {
            id: format!("{by}{day}{time}"),
            kind: "reply".into(),
            by: Some(self.who(by)),
            body: Some(body),
            day: day.into(),
            time: time.into(),
            ..Entry::default()
        }
    }
    fn did(&self, kind: &str, by: &str, day: &str, time: &str) -> Entry {
        Entry {
            id: format!("{kind}{by}{time}"),
            kind: kind.into(),
            by: Some(self.who(by)),
            day: day.into(),
            time: time.into(),
            ..Entry::default()
        }
    }
    fn row(&self, id: &str, by: &str, to: &str, title: String, day: &str, time: &str) -> Row {
        Row {
            id: id.into(),
            title,
            by: (!by.is_empty()).then(|| self.who(by)),
            to: vec![self.to(to)],
            day: day.into(),
            time: time.into(),
            ..Row::default()
        }
    }

    fn pictures_title(&self) -> String {
        self.n(
            "Pictures for the Roboko 2026 achievement",
            "Photos pour la réussite Roboko 2026",
            "صور إنجاز Roboko 2026",
        )
    }
    fn no_rush(&self) -> Entry {
        let s = self.n(
            "No rush on the video, the pictures matter more.",
            "Pas d’urgence pour la vidéo, les photos comptent plus.",
            "لا عجلة في الفيديو، الصور أهم.",
        );
        self.says("abdallah", s, "2026-12-08", "10:12")
    }

    fn mine(&self) -> Vec<Row> {
        vec![
            Row {
                new: 2,
                last: Some(self.says(
                    "ayoub",
                    self.n(
                        "Ready on Thursday, come to A103.",
                        "Prêt jeudi, passe en A103.",
                        "جاهز يوم الخميس، تعال إلى A103.",
                    ),
                    "2026-12-08",
                    "09:30",
                )),
                ..self.row(
                    "tripod",
                    "me",
                    "ayoub",
                    self.n(
                        "Lend us the DSLR tripod",
                        "Prêtez-nous le trépied du reflex",
                        "أعرنا حامل الكاميرا",
                    ),
                    "2026-12-08",
                    "09:30",
                )
            },
            Row {
                new: 1,
                due: Some("2026-12-11".into()),
                last: Some(self.says(
                    "sofiane",
                    self.n(
                        "Can we use the robot photo from Roboko?",
                        "On peut utiliser la photo du robot de Roboko ?",
                        "هل نستعمل صورة الروبوت من Roboko؟",
                    ),
                    "2026-12-07",
                    "18:00",
                )),
                ..self.row(
                    "poster",
                    "sofiane",
                    "me",
                    self.n(
                        "Poster for Hack It 2027",
                        "Affiche de Hack It 2027",
                        "ملصق Hack It 2027",
                    ),
                    "2026-12-07",
                    "18:00",
                )
            },
            Row {
                due: Some("2026-12-07".into()),
                last: Some(self.says(
                    "me",
                    self.n(
                        "Sending them tonight.",
                        "Je les envoie ce soir.",
                        "أرسلها الليلة.",
                    ),
                    "2026-12-06",
                    "18:00",
                )),
                ..self.row(
                    "captions",
                    "nour",
                    "me",
                    self.n(
                        "Captions for the open day post",
                        "Légendes de la publication des portes ouvertes",
                        "نصوص منشور الأبواب المفتوحة",
                    ),
                    "2026-12-06",
                    "18:00",
                )
            },
            Row {
                due: Some("2026-12-12".into()),
                last: Some(self.no_rush()),
                ..self.row(
                    "pictures",
                    "abdallah",
                    "media",
                    self.pictures_title(),
                    "2026-12-08",
                    "10:12",
                )
            },
            self.row(
                "cover",
                "",
                "media",
                self.n(
                    "Intro to Arduino needs a cover",
                    "Initiation à Arduino a besoin d’une couverture",
                    "ورشة مدخل إلى Arduino تحتاج غلافًا",
                ),
                "2026-12-05",
                "10:00",
            ),
            Row {
                due: Some("2026-12-17".into()),
                ..self.row(
                    "tags",
                    "nour",
                    "me",
                    self.n(
                        "Tag the open day pictures",
                        "Identifier les photos des portes ouvertes",
                        "أشّر على الأشخاص في صور الأبواب المفتوحة",
                    ),
                    "2026-12-04",
                    "10:00",
                )
            },
            self.row(
                "backup",
                "me",
                "me",
                self.n(
                    "Back up the October albums to Drive",
                    "Sauvegarder les albums d’octobre sur Drive",
                    "انسخ ألبومات أكتوبر إلى Drive",
                ),
                "2026-12-03",
                "10:00",
            ),
        ]
    }

    fn lists(&self, state: &str) -> Lists {
        if state == "empty" {
            return Lists {
                club: Some(9),
                ..Lists::default()
            };
        }
        let mut mine = self.mine();
        if state == "long" {
            mine[1].by = Some(Who {
                id: "long".into(),
                name: self.n(
                    "Abderrahmane Benmoussa-Belkacemi",
                    "Abderrahmane Benmoussa-Belkacemi",
                    "عبد الرحمن بن موسى بلقاسمي",
                ),
            });
            mine[1].title = self.n(
                "Poster, flyers and the Instagram story for Hack It 2027, the national hackathon at IGEE, with the sponsors’ logos",
                "Affiche, flyers et story Instagram pour Hack It 2027, le hackathon national à l’IGEE, avec les logos des sponsors",
                "الملصق والمطويات وقصة Instagram لـ Hack It 2027، الهاكاثون الوطني في IGEE، مع شعارات الرعاة",
            );
        }
        let done = Row {
            status: Status::Done,
            done: Some("2026-12-02".into()),
            last: Some(self.says(
                "lina",
                self.n(
                    "The director signed it.",
                    "Le directeur l’a signé.",
                    "وقّعها المدير.",
                ),
                "2026-12-02",
                "11:00",
            )),
            ..self.row(
                "room",
                "me",
                "secretary",
                self.n(
                    "Room A103 on Tue 15 Dec, 18:00",
                    "Salle A103 le mar. 15 déc., 18:00",
                    "القاعة A103 يوم الثلاثاء 15 ديسمبر، 18:00",
                ),
                "2026-12-02",
                "11:00",
            )
        };
        Lists {
            opened: vec![mine[0].clone(), done, mine[6].clone()],
            mine,
            parts: if state == "parts" {
                vec![DraftPart {
                    workshop: "w".into(),
                    name: self.n(
                        "Intro to Arduino",
                        "Initiation à Arduino",
                        "مدخل إلى Arduino",
                    ),
                    part: "artwork".into(),
                    by: Some(self.who("nour")),
                    day: "2026-12-02".into(),
                    time: "10:00".into(),
                }]
            } else {
                Vec::new()
            },
            club: (state != "withoutclub").then_some(9),
        }
    }

    fn club(&self) -> Vec<Row> {
        let gives = self.n(
            "They can give sensors and motors, not money.",
            "Ils peuvent donner des capteurs et des moteurs, pas d’argent.",
            "يمكنهم تقديم حسّاسات ومحركات، لا مالًا.",
        );
        let mine = self.mine();
        vec![
            Row {
                due: Some("2026-12-15".into()),
                last: Some(self.says("yasmine", gives, "2026-12-08", "11:05")),
                ..self.row(
                    "components",
                    "yasmine",
                    "projects",
                    self.n(
                        "Components list for Brandt Algérie",
                        "Liste des composants pour Brandt Algérie",
                        "قائمة المكونات لـ Brandt Algérie",
                    ),
                    "2026-12-08",
                    "11:05",
                )
            },
            Row {
                from: Some(self.n("Samir Haddad", "Samir Haddad", "سمير حداد")),
                organisation: Some("Brandt Algérie".into()),
                ..self.row(
                    "letter",
                    "",
                    "sponsoring",
                    self.n(
                        "Letter from Brandt Algérie",
                        "Lettre de Brandt Algérie",
                        "رسالة من Brandt Algérie",
                    ),
                    "2026-12-07",
                    "15:00",
                )
            },
            Row {
                last: Some(self.says(
                    "ayoub",
                    self.n(
                        "We need 6 more people on Saturday at 8:00.",
                        "Il nous faut 6 personnes de plus samedi à 8:00.",
                        "نحتاج 6 أشخاص إضافيين يوم السبت على 8:00.",
                    ),
                    "2026-12-07",
                    "12:00",
                )),
                ..self.row(
                    "chairs",
                    "ayoub",
                    "logistics",
                    self.n(
                        "Chairs for the open day",
                        "Chaises pour les portes ouvertes",
                        "كراسي للأبواب المفتوحة",
                    ),
                    "2026-12-07",
                    "12:00",
                )
            },
            mine[3].clone(),
            mine[4].clone(),
            mine[1].clone(),
        ]
    }

    /// What Text can hold.
    fn asked(&self) -> Vec<Block> {
        let p = |t: String| Piece {
            t,
            ..Piece::default()
        };
        vec![
            Block::P {
                c: vec![
                    p(self.n(
                        "Put them in the album ",
                        "Mets-les dans l’album ",
                        "ضعها في الألبوم ",
                    )),
                    Piece {
                        b: true,
                        ..p(self.n("before Thursday", "avant jeudi", "قبل الخميس"))
                    },
                    p(".".into()),
                ],
            },
            Block::Ul {
                items: vec![
                    vec![p(self.n("The podium", "Le podium", "المنصّة"))],
                    vec![p(self.n(
                        "The team with the medal",
                        "L’équipe avec la médaille",
                        "الفريق مع الميدالية",
                    ))],
                ],
            },
        ]
    }

    fn page(&self, state: &str) -> Page {
        let item = |text: String| Item { text, on: false };
        let file = |name: &str, size: u64| TaskFile {
            id: name.into(),
            name: name.into(),
            mime: "application/pdf".into(),
            size,
        };
        let base = Page {
            row: self.mine()[3].clone(),
            said: if state == "formatted" { self.asked() } else { Vec::new() },
            body: Some(self.n(
                "The podium, the team with the medal, and the final run on video. Put them in the Roboko 2026 album and tag the team.",
                "Le podium, l’équipe avec la médaille, et la manche finale en vidéo. Mets-les dans l’album Roboko 2026 et identifie l’équipe.",
                "المنصّة، والفريق مع الميدالية، والمحاولة النهائية بالفيديو. ضعها في ألبوم Roboko 2026 وأشّر على الفريق.",
            )),
            parts: vec![
                Part {
                    id: "p1".into(),
                    kind: "checklist".into(),
                    label: self.n("Shot list", "Liste de plans", "قائمة اللقطات"),
                    items: vec![
                        item(self.n("The podium", "Le podium", "المنصّة")),
                        item(self.n("The team with the medal", "L’équipe avec la médaille", "الفريق مع الميدالية")),
                        item(self.n("The final run, on video", "La manche finale, en vidéo", "المحاولة النهائية، بالفيديو")),
                    ],
                    ..Part::default()
                },
                Part { id: "p2".into(), kind: "file".into(), file: "f".into(), of: Some(file("Shot list.pdf", 180_000)), ..Part::default() },
                Part { id: "p3".into(), kind: "pictures".into(), album: "a".into(), name: self.n("Roboko 2026 album", "Album Roboko 2026", "ألبوم Roboko 2026"), pictures: Some(58), ..Part::default() },
            ],
            shown: true,
            opened_on: "2026-12-08".into(),
            on: true,
            runs: true,
            follows: true,
            may_take: true,
            people: vec![self.who("abdallah"), self.who("me"), self.who("rami")],
            entries: vec![self.no_rush()],
            ..Page::default()
        };
        let took = self.did("took", "me", "2026-12-08", "11:38");
        let taken = Page {
            taken: vec![self.who("me")],
            row: Row {
                status: Status::Doing,
                ..base.row.clone()
            },
            entries: vec![self.no_rush(), took.clone()],
            ..base.clone()
        };
        let gives = |p: Page| {
            Page {
            row: self.club()[0].clone(),
            body: Some(self.n(
                "Brandt gives components, not money. Which sensors and motors do this year’s projects need? Numbers per project, please.",
                "Brandt donne des composants, pas d’argent. De quels capteurs et moteurs les projets de cette année ont-ils besoin ? Les quantités par projet, s’il te plaît.",
                "تقدّم Brandt مكونات لا مالًا. ما الحسّاسات والمحركات التي تحتاجها مشاريع هذه السنة؟ الأعداد لكل مشروع من فضلك.",
            )),
            opened_on: "2026-12-07".into(),
            shown: true,
            ..p
        }
        };
        match state {
            "took" | "writing" | "sending" | "notsent" | "offline" => taken,
            "conversation" | "replyalbum" => Page {
                body: None,
                parts: Vec::new(),
                entries: vec![
                    self.no_rush(),
                    took,
                    self.says("me", self.n("I have 12 from the podium. Tagging tonight.", "J’en ai 12 du podium. Je les identifie ce soir.", "عندي 12 صورة من المنصّة. أؤشّر الليلة."), "2026-12-08", "11:40"),
                    Entry { person: Some(self.who("rami")), ..self.did("added", "abdallah", "2026-12-08", "13:55") },
                    Entry {
                        files: vec![file("final-run.mp4", 24_000_000)],
                        album: state.ends_with("album").then(|| Album { id: "a".into(), name: self.n("Roboko 2026 album", "Album Roboko 2026", "ألبوم Roboko 2026"), pictures: Some(58) }),
                        ..self.says("rami", self.n("I filmed the final run, sending it to you.", "J’ai filmé la manche finale, je te l’envoie.", "صوّرت المحاولة النهائية، سأرسلها لك."), "2026-12-08", "14:02")
                    },
                    self.says("abdallah", self.n("Perfect, thank you both.", "Parfait, merci à vous deux.", "ممتاز، شكرًا لكما."), "2026-12-08", "14:10"),
                ],
                ..taken
            },
            "done" => Page {
                row: Row { status: Status::Done, done: Some("2026-12-09".into()), ..taken.row.clone() },
                entries: vec![
                    self.no_rush(),
                    took,
                    self.says("me", self.n("All 12 are in the album and tagged.", "Les 12 sont dans l’album et identifiées.", "الصور الـ 12 كلها في الألبوم ومؤشّر عليها."), "2026-12-09", "20:15"),
                    Entry { status: Some(Status::Done), ..self.did("status", "me", "2026-12-09", "20:16") },
                ],
                ..taken
            },
            "note" => Page {
                row: self.mine()[6].clone(),
                body: Some(self.n("Open day, Intro to Arduino week 1 and 2, the robotics demo.", "Portes ouvertes, Initiation à Arduino semaines 1 et 2, la démo de robotique.", "الأبواب المفتوحة، مدخل إلى Arduino الأسبوع 1 و2، عرض الروبوتات.")),
                parts: Vec::new(),
                entries: Vec::new(),
                opened_on: "2026-12-03".into(),
                shown: false,
                may_take: false,
                ..base
            },
            "private" => Page {
                row: Row { status: Status::Doing, ..self.row("private", "yasmine", "president", self.n("Brandt Algérie, what we can offer in return", "Brandt Algérie, ce qu’on peut offrir en retour", "Brandt Algérie، ما نقدّمه في المقابل"), "2026-12-07", "16:20") },
                body: None,
                parts: Vec::new(),
                entries: vec![self.says("yasmine", self.n("They’d like their logo on the Hack It badges. Is that fine with you?", "Ils aimeraient leur logo sur les badges de Hack It. Ça te va ?", "يريدون شعارهم على شارات Hack It. هل يناسبك ذلك؟"), "2026-12-07", "16:20")],
                opened_on: "2026-12-07".into(),
                shown: false,
                ..base
            },
            "letter" => Page {
                row: Row { status: Status::Doing, ..self.club()[1].clone() },
                body: Some(self.n(
                    "Dear Wameedh, we’d like to offer sensors and small motors for your projects this year. Could we visit your club room next week?",
                    "Chère équipe de Wameedh, nous aimerions offrir des capteurs et de petits moteurs pour vos projets cette année. Pourrions-nous visiter votre local la semaine prochaine ?",
                    "عزيزنا وميض، نودّ أن نقدّم حسّاسات ومحركات صغيرة لمشاريعكم هذه السنة. هل يمكننا زيارة قاعة النادي الأسبوع القادم؟",
                )),
                parts: Vec::new(),
                letter: Some(Letter { name: self.n("Samir Haddad", "Samir Haddad", "سمير حداد"), organisation: "Brandt Algérie".into(), email: "s.haddad@brandt.example".into() }),
                taken: vec![self.who("yasmine")],
                entries: vec![self.says("yasmine", self.n("I’ll call him tomorrow. Rami, can you list what the projects need?", "Je l’appelle demain. Rami, tu peux lister ce dont les projets ont besoin ?", "سأتصل به غدًا. رامي، هل تكتب ما تحتاجه المشاريع؟"), "2026-12-07", "18:02")],
                opened_on: "2026-12-07".into(),
                ..base
            },
            "long" => Page {
                row: Row {
                    title: self.n(
                        "Poster, flyers and the Instagram story for Hack It 2027, the national hackathon at IGEE, with every sponsor’s logo in the right size",
                        "Affiche, flyers et story Instagram pour Hack It 2027, le hackathon national à l’IGEE, avec le logo de chaque sponsor à la bonne taille",
                        "الملصق والمطويات وقصة Instagram لـ Hack It 2027، الهاكاثون الوطني في IGEE، مع شعار كل راعٍ بالحجم المناسب",
                    ),
                    to: vec![self.to("media"), self.to("sponsoring")],
                    ..self.lists("long").mine[1].clone()
                },
                taken: vec![self.who("me"), self.who("rami")],
                ..base
            },
            "noton" | "offered" => {
                let said = self.says("yasmine", self.n("They can give sensors and motors, not money.", "Ils peuvent donner des capteurs et des moteurs, pas d’argent.", "يمكنهم تقديم حسّاسات ومحركات، لا مالًا."), "2026-12-07", "11:05");
                let mut entries = vec![said];
                if state == "offered" {
                    entries.push(self.did("offered", "me", "2026-12-08", "10:30"));
                }
                gives(Page { offered: state == "offered", entries, ..Page::default() })
            }
            "joined" => gives(Page {
                on: true,
                follows: true,
                people: vec![self.who("yasmine"), self.who("me")],
                offers: vec![self.who("rami")],
                entries: vec![self.did("joined", "me", "2026-12-08", "10:30")],
                ..Page::default()
            }),
            _ => base,
        }
    }

    fn targets(&self) -> Targets {
        let one = |b: &str, name: &str, people: u32, only: Option<String>| TargetTitle {
            id: b.into(),
            name: name.into(),
            builtin: Some(b.into()),
            people,
            only,
        };
        Targets {
            person: true,
            titles: vec![
                one("media_team", "Media team", 8, None),
                one(
                    "head_of_media",
                    "Head of media",
                    1,
                    Some(self.n("Imane Cherif", "Imane Cherif", "إيمان شريف")),
                ),
                one("board_member", "Board member", 11, None),
                one("logistics", "Logistics", 5, None),
            ],
        }
    }
}

fn nothing<T: 'static>() -> Callback<T> {
    Callback::new(|_| ())
}

/// `#tasks-…`: the list, a ticket, the form and Club tickets.
#[component]
pub fn TasksPreview(#[prop(into)] state: String) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let w = Words(ui.lang.get_untracked());
    let is = |l: &[&str]| l.contains(&state.as_str());
    let pc = use_pc();
    let look = Look::new();
    let club = is(&[
        "club",
        "clubteam",
        "clubempty",
        "clubdone",
        "clubloading",
        "cluberror",
        "noton",
        "offered",
        "joined",
    ]);
    look.club.set(club);
    look.view.set(match state.as_str() {
        "opened" => View::Opened,
        "due" => View::Due,
        _ => View::Mine,
    });
    look.done.set(state == "clubdone");
    if state == "clubteam" {
        look.team.set("media_team".into());
    }
    let lists = match state.as_str() {
        "loading" => ListsState::Loading,
        "error" => Load::Error("D-503".into()),
        s => Load::Ready(w.lists(s)),
    };
    let of_club = match state.as_str() {
        "clubloading" => ClubState::Loading,
        "cluberror" => Load::Error("D-503".into()),
        "clubempty" | "clubdone" => Load::Ready(Vec::new()),
        _ => Load::Ready(w.club()),
    };
    // The list alone, on both.
    let list = is(&[
        "opened",
        "due",
        "withoutclub",
        "parts",
        "empty",
        "loading",
        "error",
        "listoffline",
        "listlong",
        "none",
        "club",
        "clubteam",
        "clubempty",
        "clubdone",
        "clubloading",
        "cluberror",
    ]);
    let form_state = state.strip_prefix("form").map(str::to_string);
    let first = state == "full" && !pc.get_untracked();
    if !list && form_state.is_none() && !first {
        look.picked.set(Some(
            if club {
                "components"
            } else if state == "note" {
                "backup"
            } else {
                "pictures"
            }
            .into(),
        ));
    }
    let one = match state.as_str() {
        "oneloading" => TicketState::Loading,
        "gone" => Load::Error("W-404".into()),
        "oneerror" => Load::Error("D-503".into()),
        s => Load::Ready(w.page(s)),
    };
    let talk = Talk::new();
    if is(&["writing", "sending", "notsent", "offline"]) {
        talk.body.set(w.n(
            "Here are the podium ones, tagged.",
            "Voici celles du podium, identifiées.",
            "هذه صور المنصّة، مؤشّر عليها.",
        ));
        let sent = Sent {
            id: Some("f".into()),
            size: 2_100_000,
            ..Sent::default()
        };
        talk.files.push("podium-12.jpg", sent);
    }
    talk.sending.set(state == "sending");
    if state == "replychosen" {
        talk.album.set("a".into());
    }
    talk.waits.set(state == "offline");
    talk.failed
        .set((state == "notsent").then(|| "D-500".into()));
    talk.act_failed
        .set((state == "notdone").then(|| "D-500".into()));
    talk.status_open.set(state == "status");
    talk.delete_open.set(state == "delete");
    talk.people_open.set(state == "people");
    if state == "addpeople" {
        talk.picker.start(Vec::new());
        talk.picker.finder.words.set("Ra".into());
        talk.picker.finder.found.set(
            [
                ("r", "Rami Ziani", "رامي زياني", "rami.ziani"),
                ("b", "Rania Belaid", "رانية بلعيد", "rania.b"),
                ("m", "Rabah Merzouk", "رابح مرزوق", "rabah.m"),
            ]
            .map(|(id, en, ar, u)| {
                let title = w.to(if id == "r" { "media" } else { "logistics" });
                FoundPerson {
                    id: id.into(),
                    name: w.n(en, en, ar),
                    username: Some(u.into()),
                    title: (id != "m").then_some(title.name),
                    builtin: title.builtin,
                }
            })
            .to_vec(),
        );
        talk.picker.ticked.set(vec![wameedh_supa::contacts::Reader {
            id: "r".into(),
            name: w.n("Rami Ziani", "Rami Ziani", "رامي زياني"),
            ..Default::default()
        }]);
    }
    let form = Form::new();
    if let Some(s) = &form_state {
        form.known.set(Known {
            contacts: Vec::new(),
            targets: w.targets(),
            workshops: vec![(
                "w".into(),
                w.n(
                    "Intro to Arduino",
                    "Initiation à Arduino",
                    "مدخل إلى Arduino",
                ),
            )],
            albums: vec![("a".into(), "Roboko 2026".into())],
        });
        form.show(
            s,
            &w.page(if s == "text" { "formatted" } else { "full" }),
            "me",
        );
    }
    let offline = is(&["offline", "listoffline", "formoffline"]);
    let now = Signal::stored((TODAY, "10:30".to_string()));
    let acts = Acts {
        retry: nothing(),
        retry_club: nothing(),
        add: Callback::new(move |_| form.add()),
        leave: nothing(),
        part: nothing(),
    };
    let ticket_acts = ticket::Acts {
        back: Callback::new(move |_| look.picked.set(None)),
        retry: nothing(),
        does: nothing(),
        status: nothing(),
        reply: nothing(),
        send_file: nothing(),
        open_file: nothing(),
        tick: nothing(),
        add_people: nothing(),
        edit: Callback::new(move |p: Page| form.edit(&p)),
        delete: nothing(),
        about: nothing(),
    };
    let st = RwSignal::new(lists);
    let cl = RwSignal::new(of_club);
    let on = RwSignal::new(one);
    let at = Signal::stored(offline.then(|| "09:40".to_string()));
    let more = state == "more";
    let add = state == "replyadd";
    let album = w.n(
        "Roboko 2026 album",
        "Album Roboko 2026",
        "ألبوم Roboko 2026",
    );
    let albums = Signal::stored(vec![("a".to_string(), album)]);
    let screen = move |phone: bool| {
        let the_form = ViewFn::from(move || {
            let inside = move || {
                view! {
                    <TicketForm form=form phone=phone today=TODAY me=Signal::stored("me".to_string()) offline=offline on_save=nothing() on_send_file=nothing() />
                }
            };
            if phone {
                view! { <FormPage on_back=Callback::new(move |_| form.open.set(false))>{inside()}</FormPage> }.into_any()
            } else {
                inside().into_any()
            }
        });
        let the_one = ViewFn::from(move || {
            view! {
                <Ticket state=on talk=talk acts=ticket_acts today=TODAY phone=phone me=Signal::stored("me".to_string()) offline=offline more_start=more add_start=add
                    albums=albums />
            }
        });
        view! {
            <Tickets state=st club=cl look=look acts=acts now=now phone=phone me=Signal::stored("me".to_string())
                offline=offline loaded_at=at writing=form.open form=the_form one=the_one />
        }
    };
    view! {
        <Show when=move || pc.get() fallback=move || view! { <div class="edit-phone">{screen(true)}</div> }>
            <PcShell expanded=RwSignal::new(true)
                tools=Signal::stored(vec![Tool::People, Tool::WorkshopManagement, Tool::CheckIn, Tool::Media, Tool::Logistics])
                selected=RwSignal::new("me")>{screen(false)}</PcShell>
        </Show>
    }
}

/// `#ticketrules-…`: P7.13.
#[component]
pub fn RulesPreview(#[prop(into)] state: String) -> impl IntoView {
    let pc = use_pc();
    let names = [
        ("member", "Member"),
        ("board_member", "Board member"),
        ("president", "President"),
        ("media_team", "Media team"),
        ("head_of_media", "Head of media"),
        ("head_of_projects", "Head of projects"),
        ("logistics", "Logistics"),
        ("external_relations", "External relations"),
        ("chairman", "Chairman"),
        ("sponsoring", "Sponsoring"),
    ];
    let targets = [
        "board_member",
        "president",
        "media_team",
        "head_of_media",
        "head_of_projects",
        "logistics",
        "external_relations",
    ];
    // Figma's ticks, "A person" first.
    let grid: [(&str, [u8; 8]); 6] = [
        ("", [0, 1, 0, 0, 0, 0, 0, 1]),
        ("member", [1, 1, 0, 1, 0, 1, 1, 1]),
        ("board_member", [1; 8]),
        ("media_team", [1, 1, 0, 1, 1, 1, 1, 0]),
        ("external_relations", [1; 8]),
        ("chairman", [0, 1, 1, 0, 0, 1, 0, 1]),
    ];
    let rules = Rules {
        edit: state != "readonly",
        titles: names
            .map(|(b, n)| TargetTitle {
                id: b.into(),
                name: n.into(),
                builtin: Some(b.into()),
                people: 2,
                only: None,
            })
            .to_vec(),
        targets: targets.map(Into::into).to_vec(),
        rules: grid
            .iter()
            .flat_map(|(o, on)| {
                on.iter()
                    .enumerate()
                    .filter(|(_, x)| **x == 1)
                    .map(|(i, _)| Rule {
                        opener: (!o.is_empty()).then(|| o.to_string()),
                        target: (i > 0).then(|| targets[i - 1].to_string()),
                    })
            })
            .collect(),
    };
    let ticks = Ticks::new();
    ticks.fill(&rules);
    if ["changed", "saving", "notsaved"].contains(&state.as_str()) {
        ticks.on.update(|s| {
            s.remove(&(Some("member".into()), Some("board_member".into())));
        });
    }
    ticks.saving.set(state == "saving");
    ticks.saved.set(state == "saved");
    ticks
        .failed
        .set((state == "notsaved").then(|| "D-500".into()));
    if !pc.get_untracked() && !["full", "loading", "error"].contains(&state.as_str()) {
        ticks.open.set(Some(Some("member".into())));
    }
    let st = RwSignal::new(match state.as_str() {
        "loading" => RulesState::Loading,
        "error" => Load::Error("D-503".into()),
        _ => Load::Ready(rules),
    });
    let screen = move |phone: bool| {
        view! {
            <TicketRules state=st ticks=ticks phone=phone offline=false on_save=nothing() on_retry=nothing() on_back=nothing() />
        }
    };
    view! {
        <Show when=move || pc.get() fallback=move || view! { <div class="edit-phone">{screen(true)}</div> }>
            <PcShell expanded=RwSignal::new(true)
                tools=Signal::stored(vec![Tool::People, Tool::WorkshopManagement, Tool::CheckIn, Tool::Media, Tool::Logistics])
                selected=RwSignal::new("people")>{screen(false)}</PcShell>
        </Show>
    }
}
