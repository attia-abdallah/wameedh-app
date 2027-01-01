//! Debug addresses of the project space (P6.19): Figma's Smart greenhouse (238:77513), on Tue
//! 8 Dec 2026, read by Mehdi Saadi, who is on it, or by Yacine Ouali, who mentors it.

use leptos::prelude::*;
use serde_json::{Value, json};
use wameedh_core::Lang;
use wameedh_supa::learning::TaskPage;
use wameedh_supa::people::FoundPerson;
use wameedh_supa::projects::{Mate, Space};
use wameedh_supa::workshop_tasks::{Scope, Task, Tasks};

use crate::app::Ui;
use crate::screens::project_space::{
    Acts, NoProject, ProjectSpace, ProjectTask, SpaceForm, Tab, TaskActs,
};
use crate::screens::task_editor::{EditorActs, TaskEditor, TaskForm};
use crate::screens::workshop_task_page::{WorkActs, WorkForm};
use crate::shared::leaving::Leaving;
use crate::shared::load::Load;

fn nothing<T: 'static>() -> Callback<T> {
    Callback::new(|_| ())
}

struct Sample {
    lang: Lang,
    runs: bool,
}

impl Sample {
    fn n(&self, en: &str, fr: &str, ar: &str) -> String {
        match self.lang {
            Lang::En => en,
            Lang::Fr => fr,
            Lang::Ar => ar,
        }
        .into()
    }

    fn omar(&self) -> Value {
        json!({ "id": "4", "name": self.n("Omar Bensaid", "Omar Bensaid", "عمر بن سعيد") })
    }

    fn meriem(&self) -> Value {
        json!({ "id": "5", "name": self.n("Meriem Kaci", "Meriem Kaci", "مريم قاسي") })
    }

    fn yacine(&self) -> String {
        self.n("Yacine Ouali", "Yacine Ouali", "ياسين والي")
    }

    fn wire(&self) -> Value {
        json!({ "id": "t1", "title": self.n("Wire the soil sensor", "Câbler le capteur d’humidité", "توصيل حساس التربة"),
            "state": "open", "due": "2026-12-13T23:59", "for_team": true, "to": [self.omar(), self.meriem()] })
    }

    fn pump(&self) -> Value {
        json!({ "id": "t2", "title": self.n("Pump relay board", "Carte relais de la pompe", "لوحة مرحّل المضخة"),
            "state": "handed", "at": "2026-12-07T19:02", "to": [self.omar()] })
    }

    fn objective(&self) -> Value {
        json!([{ "k": "p", "c": [{ "t": self.n(
            "Water the faculty garden on its own with an ESP32, soil sensors and a pump, and put the data on a small web page anyone can open.",
            "Arroser tout seul le jardin de la faculté avec un ESP32, des capteurs d’humidité et une pompe, et publier les données sur une petite page web ouverte à tous.",
            "سقي حديقة الكلية تلقائيًا بـ ESP32 وحساسات تربة ومضخة، ونشر البيانات على صفحة ويب صغيرة يفتحها أي أحد.",
        ) }] }])
    }

    fn space(&self, state: &str) -> Space {
        let name = match state {
            "long" => self.n(
                "An automatic watering, lighting and ventilation system for the greenhouse behind building B",
                "Un système automatique d’arrosage, d’éclairage et de ventilation pour la serre derrière le bâtiment B",
                "نظام آلي للسقي والإضاءة والتهوية للبيت البلاستيكي خلف المبنى B",
            ),
            _ => self.n(
                "Smart greenhouse",
                "Serre intelligente",
                "البيت البلاستيكي الذكي",
            ),
        };
        let mut wire = self.wire();
        if state == "long" {
            wire["title"] = json!(self.n(
                "Wire the soil sensor, the two pumps and the light relay to the ESP32, then test each of them on its own",
                "Câbler le capteur d’humidité, les deux pompes et le relais de lumière sur l’ESP32, puis tester chacun séparément",
                "توصيل حساس التربة والمضختين ومرحّل الإضاءة بـ ESP32 ثم تجربة كل واحد منها على حدة",
            ));
            wire["state"] = json!("overdue");
            wire["due"] = json!("2026-12-06T23:59");
        }
        let tasks = if matches!(state, "none" | "mentornone") {
            json!([])
        } else {
            json!([wire, self.pump(),
                { "id": "t3", "title": self.n("Choose the sensors", "Choisir les capteurs", "اختيار الحساسات"),
                  "state": "done", "everyone": true, "for_team": true, "done_at": "2026-12-01T18:00" },
                { "id": "t4", "title": self.n("Sketch the web page", "Esquisser la page web", "رسم صفحة الويب"),
                  "state": "done", "to": [self.meriem()], "done_at": "2026-11-28T12:00" }])
        };
        let mut omar = self.omar();
        omar["part"] = json!(self.n("Firmware", "Firmware", "البرمجيات المدمجة"));
        let mut meriem = self.meriem();
        meriem["part"] = json!(self.n("Sensors", "Capteurs", "الحساسات"));
        serde_json::from_value(json!({
            "id": "p2", "name": name, "now": "2026-12-08T09:41", "started": "2026-11-02",
            "mentor": { "id": "0", "name": self.yacine() }, "runs": self.runs, "inside": !self.runs,
            "waiting": u32::from(self.runs && state != "mentornone"),
            "objective": self.objective(), "parts": [], "tasks": tasks,
            "team": [omar, meriem, { "id": "1", "name": self.n("Mehdi Saadi", "Mehdi Saadi", "مهدي سعدي"),
                "part": self.n("Mechanics", "Mécanique", "الميكانيك") }],
        }))
        .unwrap_or_default()
    }

    fn body(&self) -> Value {
        json!([{ "k": "p", "c": [{ "t": self.n(
            "Wire the sensor to the ESP32’s analog input and read it every minute. Hand in a photo of the wiring and the values you got dry and wet.",
            "Câble le capteur sur l’entrée analogique de l’ESP32 et lis-le chaque minute. Rends une photo du câblage et les valeurs obtenues à sec et mouillé.",
            "وصّل الحساس بالمدخل التناظري لـ ESP32 واقرأه كل دقيقة. سلّم صورة للتوصيل والقيم التي حصلت عليها جافًا ومبللًا.",
        ) }] }])
    }

    fn task(&self, state: &str) -> TaskPage {
        let mut p = if state.starts_with("check") && state != "checkopen" {
            self.pump()
        } else {
            self.wire()
        };
        p["project"] = json!("p2");
        p["now"] = json!("2026-12-08T09:41");
        p["runs"] = json!(self.runs);
        p["body"] = self.body();
        p["files"] = json!([{ "file": "f1", "name": "soil-sensor.pdf", "size": 412_000, "mime": "application/pdf" }]);
        p["mine"] = json!(!self.runs);
        let said = self.n(
            "The sensor reads well dry. Try it again in wet soil, and write both values.",
            "Le capteur lit bien à sec. Réessaie dans la terre mouillée, et note les deux valeurs.",
            "الحساس يقرأ جيدًا وهو جاف. جرّبه من جديد في تربة مبللة واكتب القيمتين.",
        );
        let work = json!({ "files": [{ "file": "f2", "name": "wiring.jpg", "size": 1_800_000, "mime": "image/jpeg" },
                { "link": "https://github.com/wameedh/greenhouse", "name": "wameedh/greenhouse" }],
            "note": self.n("Dry: 3100. Wet: 1250.", "À sec : 3100. Mouillé : 1250.", "جاف: 3100. مبلل: 1250."),
            "by": self.n("Omar Bensaid", "Omar Bensaid", "عمر بن سعيد") });
        match state {
            "task" | "taskask" => p["may"] = json!(true),
            "taskreopened" | "checkreopened" => {
                p["state"] = json!("reopened");
                p["may"] = json!(!self.runs);
                p["work"] = work;
                p["work"]["comment"] = json!(said);
                p["work"]["done_by"] = json!(self.yacine());
            }
            "taskhanded" | "check" | "checking" | "notchecked" => {
                p["state"] = json!("handed");
                p["at"] = json!("2026-12-07T19:02");
                p["work"] = work;
            }
            "taskvalidated" | "checkdone" => {
                p["state"] = json!("done");
                p["at"] = json!("2026-12-07T19:02");
                p["done_at"] = json!("2026-12-08T08:10");
                p["work"] = work;
                p["work"]["comment"] = json!(self.n(
                    "Clean wiring, well done.",
                    "Câblage propre, bravo.",
                    "توصيل نظيف، أحسنت."
                ));
                p["work"]["done_by"] = json!(self.yacine());
            }
            _ => {}
        }
        serde_json::from_value(p).unwrap_or_default()
    }

    fn editor(&self, state: &str) -> TaskForm {
        let s = self.space("mentor");
        let p = self.task("checkopen");
        let all = Tasks {
            project: true,
            may_all: true,
            people: s
                .team
                .iter()
                .map(|m| wameedh_supa::learning::Named {
                    id: m.id.clone(),
                    name: m.name.clone(),
                })
                .collect(),
            ..Tasks::default()
        };
        let task = if state == "new" {
            Task::default()
        } else {
            Task {
                scope: Scope::People,
                to: p.line.to.iter().map(|x| x.id.clone()).collect(),
                names: p.line.to.iter().map(|x| x.name.clone()).collect(),
                id: p.line.id,
                title: p.line.title,
                due: p.line.due,
                body: p.body,
                files: p.files,
                ..Task::default()
            }
        };
        let form = TaskForm::new();
        form.fill(&all, &task);
        form.of.set(Load::Ready(all));
        form.open.set(true);
        form.deleting.set(state == "editdelete");
        form
    }
}

#[component]
pub fn SpaceSample(state: String, phone: bool) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let s = state.as_str();
    let is = |l: &[&str]| l.contains(&s);
    let mentors = s.starts_with("mentor")
        || s.starts_with("check")
        || is(&[
            "add",
            "addfound",
            "notadded",
            "mate",
            "takeoff",
            "notchecked",
            "new",
            "edit",
            "editdelete",
        ]);
    let w = Sample {
        lang: ui.lang.get_untracked(),
        runs: mentors,
    };
    let offline = Signal::stored(s == "offline");
    if s == "notin" {
        return view! { <NoProject on_back=nothing() on_see=nothing() phone=phone /> }.into_any();
    }
    if is(&["new", "edit", "editdelete"]) {
        let form = w.editor(s);
        let acts = EditorActs {
            attach: nothing(),
            save: nothing(),
            delete: nothing(),
            close: nothing(),
            reopen: nothing(),
            retry: nothing(),
        };
        let leaving = Leaving::page(form.open, form.changed(), form.saving.into());
        return view! { <TaskEditor form=form acts=acts leaving=leaving offline=offline phone=phone /> }
            .into_any();
    }
    let form = SpaceForm::new();
    if s.starts_with("task") && s != "takeoff" || s.starts_with("check") || s == "notchecked" {
        let work = WorkForm::new();
        let page = w.task(s);
        if s == "taskask" || s == "taskreopened" {
            let has = w.task("taskhanded").work.unwrap_or_default();
            work.files.fill(None, Some(has.files));
            work.note.set(has.note.unwrap_or_default());
            work.asking.set(s == "taskask");
        }
        form.busy.set(s == "checking");
        if s == "notchecked" {
            form.failed.set(Some("D-503".into()));
        }
        let acts = TaskActs {
            back: nothing(),
            retry: nothing(),
            open: nothing(),
            edit: nothing(),
            check: nothing(),
            work: WorkActs {
                attach: nothing(),
                link: nothing(),
                remove: nothing(),
                hand_in: nothing(),
            },
        };
        return view! {
            <ProjectTask state=Signal::stored(Load::Ready(page)) form=form work=work acts=acts offline=offline phone=phone />
        }
        .into_any();
    }
    let space = w.space(s);
    form.tab.set(match s {
        "team" | "mentorteam" | "add" | "addfound" | "notadded" | "mate" | "takeoff" => Tab::Team,
        "about" | "mentorabout" | "leave" | "leaving" | "notleft" => Tab::About,
        _ => Tab::Tasks,
    });
    if is(&["add", "addfound", "notadded"]) {
        form.add();
        if s != "add" {
            let sara = w.n("Sara Meziane", "Sara Meziane", "سارة مزيان");
            form.finder.words.set("sara".into());
            form.finder.found.set(vec![FoundPerson {
                id: "6".into(),
                name: sara.clone(),
                username: Some("sara.meziane".into()),
                title: None,
                builtin: None,
            }]);
            form.picked.set(Some(("6".into(), sara)));
        }
        if s == "notadded" {
            form.failed.set(Some("D-409".into()));
        }
    }
    let first: Mate = space.team.first().cloned().unwrap_or_default();
    if s == "mate" {
        form.change(first);
    } else if s == "takeoff" {
        form.mate.set(Some(first));
        form.taking_off.set(true);
    }
    if is(&["leave", "leaving", "notleft"]) {
        form.leaving.set(true);
        form.busy.set(s == "leaving");
        form.failed
            .set((s == "notleft").then(|| "D-503".to_string()));
    }
    let called = space.name.clone();
    let me = if mentors { "0" } else { "1" };
    let load = match s {
        "loading" => Load::Loading,
        "error" => Load::Error("D-503".into()),
        _ => Load::Ready(space),
    };
    let acts = Acts {
        back: nothing(),
        retry: nothing(),
        task: nothing(),
        new_task: nothing(),
        requests: nothing(),
        person: nothing(),
        mate: nothing(),
        take_off: nothing(),
        leave: nothing(),
        projects: nothing(),
    };
    view! {
        <ProjectSpace state=Signal::stored(load) form=form acts=acts me=Signal::stored(Some(me.to_string()))
            called=Signal::stored(called) offline=offline phone=phone />
    }
    .into_any()
}
