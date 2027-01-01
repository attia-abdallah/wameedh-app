//! Debug addresses of Projects (P6.06 to P6.08): Figma's Smart greenhouse, Nour 2 and The
//! Wameedh app (235:81037, 237:79885, 237:81763), on Tue 8 Dec 2026, in every state.

use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::people::{Catalogue, FoundPerson};
use wameedh_supa::projects::{Home, Mate, Next, Page, Refused, Request, Row};
use wameedh_supa::tasks::Who;

use super::project_space::SpaceSample;
use crate::app::Ui;
use crate::screens::project::{Acts as ProjectActs, Asking, Project};
use crate::screens::project_form::{ProjectForm, ProjectFormPage};
use crate::screens::project_requests::{Acts as RequestsActs, Answering, ProjectRequests};
use crate::screens::projects::{Acts, Beside, Menu, Projects};
use crate::screens::shell::{PcShell, PhoneShell, TabId, Tool, Who as Reader, use_pc};
use crate::shared::load::Load;

const TODAY: Day = Day {
    year: 2026,
    month: 12,
    day: 8,
};

fn nothing<T: 'static>() -> Callback<T> {
    Callback::new(|_| ())
}

#[derive(Clone, Copy)]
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

    fn name(&self, i: usize) -> String {
        let (en, ar) = [
            ("Yacine Ouali", "ياسين والي"),
            ("Mehdi Saadi", "مهدي سعدي"),
            ("Abdallah Attia", "عبد الله عطية"),
            ("Lina Haddad", "لينا حداد"),
            ("Omar Bensaid", "عمر بن سعيد"),
            ("Meriem Kaci", "مريم قاسي"),
            ("Sara Meziane", "سارة مزيان"),
            ("Anis Ferhat", "أنيس فرحات"),
            ("Lina Hamidi", "لينا حميدي"),
        ][i];
        self.n(en, en, ar)
    }

    fn who(&self, i: usize) -> Option<Who> {
        Some(Who {
            id: i.to_string(),
            name: self.name(i),
        })
    }

    fn rows(&self) -> Vec<Row> {
        let row =
            |id: &str, name: String, about: String, mentor: Option<usize>, looking: String| Row {
                id: id.into(),
                name,
                about: Some(about),
                mentor: mentor.and_then(|i| self.who(i)),
                looking: Some(looking),
                show_team: true,
                people: 2,
                ..Row::default()
            };
        vec![
            Row {
                places: Some(4),
                left: Some(2),
                ..row(
                    "p1",
                    self.n("Nour 2", "Nour 2", "نور 2"),
                    self.n(
                        "A faster line follower for Roboko 2027",
                        "Un suiveur de ligne plus rapide pour Roboko 2027",
                        "روبوت أسرع لتتبع الخط من أجل Roboko 2027",
                    ),
                    Some(1),
                    self.n(
                        "firmware and PCB design",
                        "firmware et conception de PCB",
                        "البرمجة المضمّنة وتصميم PCB",
                    ),
                )
            },
            Row {
                places: Some(6),
                left: Some(3),
                people: 4,
                ..row(
                    "p2",
                    self.n(
                        "Smart greenhouse",
                        "Serre intelligente",
                        "البيت البلاستيكي الذكي",
                    ),
                    self.n(
                        "ESP32, soil sensors and a pump, for the faculty garden",
                        "ESP32, capteurs de sol et une pompe, pour le jardin de la faculté",
                        "ESP32 وحساسات تربة ومضخة، لحديقة الكلية",
                    ),
                    Some(0),
                    self.n(
                        "embedded C and mechanics",
                        "C embarqué et mécanique",
                        "لغة C المضمّنة، الميكانيكا",
                    ),
                )
            },
            Row {
                places: Some(5),
                left: Some(2),
                ..row(
                    "p3",
                    self.n("The Wameedh app", "L’application Wameedh", "تطبيق وميض"),
                    self.n(
                        "The app you are using, in Rust",
                        "L’application que tu utilises, en Rust",
                        "التطبيق الذي تستعمله، بلغة Rust",
                    ),
                    Some(2),
                    self.n(
                        "Rust and interface design",
                        "Rust et design d’interface",
                        "Rust وتصميم الواجهات",
                    ),
                )
            },
            Row {
                hidden_on: Some("2026-12-01".into()),
                ..row(
                    "p4",
                    self.n(
                        "Club 3D printer",
                        "Imprimante 3D du club",
                        "طابعة النادي ثلاثية الأبعاد",
                    ),
                    self.n(
                        "Rebuild the old printer for everyone",
                        "Remonter l’ancienne imprimante pour tous",
                        "إعادة بناء الطابعة القديمة للجميع",
                    ),
                    None,
                    String::new(),
                )
            },
            Row {
                hidden_on: Some("2026-11-09".into()),
                ..row(
                    "p5",
                    self.n(
                        "Oscilloscope probe kit",
                        "Kit de sondes d’oscilloscope",
                        "طقم مجسّات راسم الإشارة",
                    ),
                    self.n(
                        "Cheap probes the club can lend",
                        "Des sondes pas chères que le club peut prêter",
                        "مجسّات رخيصة يعيرها النادي",
                    ),
                    Some(3),
                    String::new(),
                )
            },
        ]
    }

    fn home(&self, state: &str) -> Home {
        let head = matches!(
            state,
            "head" | "menu" | "hidden" | "mentor" | "mentorfound" | "delete" | "notdone"
        ) || state.starts_with("form");
        let mut projects = self.rows();
        if !head {
            projects.retain(|r| r.hidden_on.is_none());
        }
        if !matches!(state, "notjoined" | "visitor" | "none") {
            projects[1].mine = true;
            projects[1].next = Some(Next {
                title: self.n(
                    "Wire the soil sensor",
                    "Câbler le capteur d’humidité",
                    "توصيل حساس التربة",
                ),
                due: Some("2026-12-13T23:59".into()),
            });
        }
        if state == "none" {
            projects.clear();
        }
        if state == "long" {
            projects[0].name = self.n(
                "An automatic watering, lighting and ventilation system for the greenhouse behind building B",
                "Un système automatique d’arrosage, d’éclairage et de ventilation pour la serre derrière le bâtiment B",
                "نظام آلي للسقي والإضاءة والتهوية للبيت البلاستيكي خلف المبنى B",
            );
            projects[2].left = Some(0);
        }
        Home {
            edits: head,
            all: head,
            mentors: false,
            waiting: if head { 5 } else { 0 },
            projects,
        }
    }

    fn page(&self, state: &str) -> Page {
        let mut row = self.rows().remove(1);
        row.looking = Some(self.n(
            "Embedded C, mechanics",
            "C embarqué, mécanique",
            "لغة C المضمّنة، الميكانيكا",
        ));
        let elsewhere = state == "elsewhere";
        if state == "noneleft" {
            row.left = Some(0);
        }
        if state == "long" {
            row.name = self.home("long").projects[0].name.clone();
        }
        if state == "washidden" {
            row.hidden_on = Some("2026-12-01".into());
        }
        let mate = |i: usize, part: String| Mate {
            id: i.to_string(),
            name: self.name(i),
            part: Some(part),
        };
        let refused = matches!(state, "refused" | "refusednoword");
        Page {
            row,
            inside: state == "accepted",
            runs: state == "washidden",
            objective: serde_json::from_value(serde_json::json!([{ "k": "p", "c": [{ "t": self.n(
                "Water the faculty garden on its own with an ESP32, soil sensors and a pump, and put the data on a small web page anyone can open.",
                "Arroser seul le jardin de la faculté avec un ESP32, des capteurs de sol et une pompe, et mettre les données sur une petite page web que tout le monde peut ouvrir.",
                "سقي حديقة الكلية آليًا بواسطة ESP32 وحساسات تربة ومضخة، ووضع البيانات في صفحة ويب صغيرة يفتحها أي شخص.",
            ) }] }]))
            .unwrap_or_default(),
            can_ask: !elsewhere && !matches!(state, "accepted" | "visitor" | "login" | "notopen"),
            elsewhere: elsewhere.then(|| self.rows()[0].name.clone()),
            asked_on: matches!(state, "asked" | "notwithdrawn").then(|| "2026-12-08".into()),
            refused: refused.then(|| Refused {
                word: (state == "refused").then(|| {
                    self.n(
                        "We’re full for now, ask again in February.",
                        "On est complets pour l’instant, redemande en février.",
                        "اكتمل العدد حاليًا، اطلب من جديد في فيفري.",
                    )
                }),
                by: Some(self.name(0)),
            }),
            team: (state != "noteam").then(|| {
                vec![
                    mate(4, self.n("Firmware", "Firmware", "البرمجة المضمّنة")),
                    mate(5, self.n("Sensors", "Capteurs", "الحساسات")),
                ]
            }),
            ..Page::default()
        }
    }

    fn requests(&self, state: &str) -> Vec<Request> {
        let one = |i: usize, project: usize, part: String, why: String| Request {
            id: format!("r{i}"),
            person: self.who(i),
            project_name: self.rows()[project].name.clone(),
            part: Some(part),
            why: Some(why),
            status: "waiting".into(),
            on: "2026-12-08".into(),
            ..Request::default()
        };
        let mut all = vec![
            one(
                6,
                1,
                self.n("embedded C", "C embarqué", "لغة C المضمّنة"),
                self.n(
                    "I built a soil sensor with an Arduino last year and want to learn the ESP32.",
                    "J’ai fait un capteur de sol avec un Arduino l’an dernier et je veux apprendre l’ESP32.",
                    "صنعت حساس تربة بـArduino العام الماضي وأريد تعلّم ESP32.",
                ),
            ),
            one(
                7,
                if state == "mentor" { 1 } else { 0 },
                self.n("PCB design", "conception de PCB", "تصميم PCB"),
                self.n(
                    "I routed two boards in KiCad during the workshop.",
                    "J’ai routé deux cartes dans KiCad pendant l’atelier.",
                    "رسمت لوحتين في KiCad خلال الورشة.",
                ),
            ),
            one(
                8,
                2,
                self.n("interface design", "design d’interface", "تصميم الواجهات"),
                self.n(
                    "I design posters for the club and want to try screens.",
                    "Je fais les affiches du club et je veux essayer les écrans.",
                    "أصمم ملصقات النادي وأريد تجربة الشاشات.",
                ),
            ),
        ];
        match state {
            "mentor" => all.truncate(2),
            "empty" => all.clear(),
            "decided" => {
                all[0].status = "accepted".into();
                all[0].by_me = true;
                all[1].status = "refused".into();
            }
            "noneleft" => all[0].full = true,
            _ => {}
        }
        all
    }
}

/// `#projects-…`, `#project-…` and `#projectrequests-…`: P6.06, P6.07, P6.08.
#[component]
pub fn ProjectsPreview(#[prop(into)] state: String, of: Beside) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let w = Words(ui.lang.get_untracked());
    let is = |l: &[&str]| l.contains(&state.as_str());
    let pc = use_pc();
    let s = state.as_str();
    let on_list = of == Beside::List;
    let on_one = matches!(of, Beside::Project(_));
    let requests_on = of == Beside::Requests;
    let mut home = w.home(match (&of, s) {
        (Beside::List, s) => s,
        (Beside::Requests, "mentor") => "full",
        (Beside::Requests, _) => "head",
        (_, "visitor" | "login") => "visitor",
        (_, "accepted") => "full",
        _ => "notjoined",
    });
    if requests_on && s == "mentor" {
        home.mentors = true;
        home.waiting = 2;
    }
    let lists = match s {
        "loading" if on_list => Load::Loading,
        "error" if on_list => Load::Error("D-503".into()),
        _ => Load::Ready(home),
    };
    let one = match s {
        "loading" => Load::Loading,
        "error" => Load::Error("D-503".into()),
        "gone" => Load::Error("W-404".into()),
        s => Load::Ready(w.page(s)),
    };
    let requests = match s {
        "loading" => Load::Loading,
        "error" => Load::Error("D-503".into()),
        s => Load::Ready(w.requests(s)),
    };
    let menu = Menu::new();
    let greenhouse = w.rows().remove(1);
    let found = || {
        vec![FoundPerson {
            id: "0".into(),
            name: w.name(0),
            username: Some("yacine.ouali".into()),
            title: None,
            builtin: None,
        }]
    };
    if on_list {
        match s {
            "menu" | "notdone" => menu.show(greenhouse),
            "mentor" | "mentorfound" => {
                menu.of.set(Some(greenhouse));
                menu.choose_mentor();
            }
            "delete" => {
                menu.of.set(Some(greenhouse));
                menu.deleting.set(true);
            }
            _ => {}
        }
        if s == "notdone" {
            menu.failed.set(Some("D-503".into()));
        }
        if s == "mentorfound" {
            menu.finder.words.set("yacine".into());
            menu.finder.found.set(found());
            menu.picked.set(Some(("0".into(), w.name(0))));
        }
    }
    let form = ProjectForm::new();
    if on_list && let Some(f) = s.strip_prefix("form") {
        if matches!(f, "new" | "noname") {
            form.add();
        } else {
            let mut p = w.page("full");
            p.row.looking = Some(w.n(
                "Embedded C and mechanics",
                "C embarqué et mécanique",
                "لغة C المضمّنة والميكانيكا",
            ));
            p.row.places = Some(6);
            form.edit(&p);
        }
        match f {
            "noname" => form.tried.set(true),
            "saving" => form.saving.set(true),
            "notsaved" => form.failed.set(Some("D-500".into())),
            "who" => form.who_open.set(true),
            "mentor" => {
                form.mentor_open.set(true);
                form.finder.words.set("yacine".into());
                form.finder.found.set(found());
                form.picked.set(Some(("0".into(), w.name(0))));
            }
            _ => {}
        }
    }
    let asking = Asking::new();
    if on_one && is(&["ask", "asknew", "sending", "notsent"]) {
        asking.open.set(true);
        if s != "asknew" {
            asking
                .part
                .set(w.n("Embedded C", "C embarqué", "لغة C المضمّنة"));
            asking
                .why
                .set(w.requests("full")[0].why.clone().unwrap_or_default());
        }
        asking.busy.set(s == "sending");
    }
    asking.log_in.set(on_one && s == "login");
    if on_one && is(&["notsent", "notwithdrawn"]) {
        asking.failed.set(Some("D-503".into()));
    }
    let answering = Answering::new();
    if requests_on {
        match s {
            "message" | "messagenotsent" | "messagesending" => {
                answering.of.set(w.requests("full").into_iter().nth(1));
                answering.word.set(w.n(
                    "We’re full for now, ask again in February.",
                    "On est complets pour l’instant, redemande en février.",
                    "اكتمل العدد حاليًا، اطلب من جديد في فيفري.",
                ));
                answering.open.set(true);
                if s == "messagenotsent" {
                    answering.failed.set(Some(("r7".into(), "D-503".into())));
                }
                if s == "messagesending" {
                    answering.busy.set(Some("r7".into()));
                }
            }
            "accepting" => answering.busy.set(Some("r6".into())),
            "taken" => answering.failed.set(Some(("r6".into(), "D-409".into()))),
            _ => {}
        }
    }
    let offline = is(&["offline", "formoffline"]);
    let visitor = is(&["visitor", "login"]);
    let only = (s == "mentor" && requests_on).then(|| w.rows()[1].name.clone());
    let beside = RwSignal::new(of);
    let hidden = RwSignal::new(s == "hidden");
    let list = Callback::new(move |()| {
        form.open.set(false);
        beside.set(Beside::List);
    });
    let acts = Acts {
        open: Callback::new(move |id| beside.set(Beside::Project(id))),
        space: Callback::new(move |id| beside.set(Beside::Space(id))),
        requests: Callback::new(move |()| beside.set(Beside::Requests)),
        list,
        add: Callback::new(move |()| form.add()),
        edit: Callback::new(move |_| form.edit(&w.page("full"))),
        change: nothing(),
        delete: nothing(),
        retry: nothing(),
        inbox: nothing(),
    };
    let one_acts = ProjectActs {
        back: list,
        space: nothing(),
        retry: nothing(),
        person: nothing(),
        ask: nothing(),
        withdraw: nothing(),
        log_in: nothing(),
        create: nothing(),
    };
    let requests_acts = RequestsActs {
        back: list,
        retry: nothing(),
        person: nothing(),
        answer: nothing(),
    };
    let lists = RwSignal::new(lists);
    let one = RwSignal::new(one);
    let requests = RwSignal::new(requests);
    let only = Signal::stored(only);
    let at = Signal::stored(offline.then(|| "09:40".to_string()));
    let inbox = if visitor { 0 } else { 3 };
    let catalogue = RwSignal::new(Catalogue::default());
    let space_state = StoredValue::new(state.clone());
    let screen = move |phone: bool| {
        let the_form = ViewFn::from(move || {
            view! { <ProjectFormPage form=form phone=phone catalogue=catalogue offline=offline on_save=nothing() on_back=list /> }
        });
        let the_one = ViewFn::from(move || {
            view! { <Project state=one asking=asking acts=one_acts today=TODAY phone=phone visitor=visitor offline=offline /> }
        });
        let the_requests = ViewFn::from(move || {
            view! { <ProjectRequests state=requests answering=answering acts=requests_acts today=TODAY phone=phone only=only offline=offline /> }
        });
        let the_space = ViewFn::from(
            move || view! { <SpaceSample state=space_state.get_value() phone=phone /> },
        );
        let over = (
            the_form.clone(),
            the_one.clone(),
            the_requests.clone(),
            the_space.clone(),
        );
        let paged = move || form.open.get() || beside.with(|b| *b != Beside::List);
        let page = move || {
            let page = match (form.open.get(), beside.get()) {
                (true, _) => over.0.run(),
                (_, Beside::Project(_)) => over.1.run(),
                (_, Beside::Requests) => over.2.run(),
                _ => over.3.run(),
            };
            view! { <div class="edit-phone"><div class="pj pj-paged">{page}</div></div> }
        };
        let tab = move || {
            view! {
                <Projects state=lists beside=beside hidden=hidden menu=menu acts=acts today=TODAY phone=phone
                    me=Some("me".to_string()) inbox=inbox offline=offline loaded_at=at writing=form.open
                    form=the_form.clone() one=the_one.clone() requests=the_requests.clone() space=the_space.clone() />
            }
        };
        if !phone {
            return tab().into_any();
        }
        let tab = StoredValue::new_local(tab);
        view! {
            <Show when=move || !paged() fallback=page.clone()>
                <PhoneShell who=Signal::stored(if visitor { Reader::Visitor } else { Reader::PowerHolder }) selected=RwSignal::new(TabId::Projects)
                    inbox=inbox offline=false bare=true on_inbox=nothing() on_search=nothing()>
                    {tab.with_value(|t| t())}
                </PhoneShell>
            </Show>
        }
        .into_any()
    };
    let tools = if visitor {
        vec![]
    } else {
        vec![
            Tool::People,
            Tool::WorkshopManagement,
            Tool::CheckIn,
            Tool::Media,
            Tool::Logistics,
        ]
    };
    view! {
        <Show when=move || pc.get() fallback=move || screen(true)>
            <PcShell expanded=RwSignal::new(true) tools=Signal::stored(tools.clone()) selected=RwSignal::new("projects")>{screen(false)}</PcShell>
        </Show>
    }
}
