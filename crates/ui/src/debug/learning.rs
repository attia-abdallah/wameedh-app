//! Debug addresses of the learning space (P3.01 to P3.03, P3.06, P3.07), a workshop's tasks
//! (P3.04) and their hand-ins (P3.05): Figma's Embedded Systems on Fri 11 Dec 2026.

use leptos::prelude::*;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use wameedh_core::Lang;
use wameedh_supa::learning::{Named, Space, TaskPage};
use wameedh_supa::session_content::Attached;
use wameedh_supa::workshop_tasks::{HandIns, MyPeople, Task, Tasks};

use crate::addresses::Learn;
use crate::app::Ui;
use crate::controls::SelectOption;
use crate::screens::hand_ins::{
    HandActs, HandInView, HandList, HandsForm, HandsScreen, ReopenSheet,
};
use crate::screens::learning::{Acts, LearningScreen, Pages};
use crate::screens::my_team::{JobEditor, JobForm, MyTeamView, PersonView, Signing, TeamActs};
use crate::screens::session_files::Going;
use crate::screens::shell::{PcShell, Tool, use_pc};
use crate::screens::task_editor::{EditorActs, TaskEditor, TaskForm};
use crate::screens::task_words::say;
use crate::screens::workshop_task_page::{WorkActs, over, stopped};
use crate::screens::workshop_tasks::{TasksActs, TasksScreen};
use crate::shared::leaving::Leaving;
use crate::shared::load::Load;

const NOW: &str = "2026-12-11T18:00";

fn nothing<T: 'static>() -> Callback<T> {
    Callback::new(|_| ())
}

fn of<T: DeserializeOwned>(v: Value) -> T {
    serde_json::from_value(v).expect("a drawn state")
}

/// What didn't go, as the app says it.
fn failed(lang: Lang, key: &str, name: &str, code: &str) -> String {
    say(
        lang,
        key,
        [("name", name.to_string()), ("code", code.to_string())],
    )
}

fn text(s: &str) -> Value {
    json!([{ "k": "p", "c": [{ "t": s }] }])
}

/// Its parts laid over what the state changes.
fn with(mut v: Value, more: Value) -> Value {
    if let (Some(a), Value::Object(b)) = (v.as_object_mut(), more) {
        a.extend(b);
    }
    v
}

#[derive(Clone, Copy)]
struct Words(Lang);

impl Words {
    fn n(self, en: &'static str, fr: &'static str, ar: &'static str) -> &'static str {
        match self.0 {
            Lang::En => en,
            Lang::Fr => fr,
            Lang::Ar => ar,
        }
    }
    fn who(self, id: &str) -> &'static str {
        match id {
            "amina" => self.n("Amina Belkacem", "Amina Belkacem", "أمينة بلقاسم"),
            "rayan" => self.n("Rayan Boudiaf", "Rayan Boudiaf", "ريان بوضياف"),
            "karim" => self.n("Karim Ait Ali", "Karim Ait Ali", "كريم آيت علي"),
            "nour" => self.n("Nour Hamidi", "Nour Hamidi", "نور حميدي"),
            "walid" => self.n("Walid Amrani", "Walid Amrani", "وليد عمراني"),
            "rania" => self.n("Rania Saidi", "Rania Saidi", "رانيا سعيدي"),
            "sara" => self.n("Sara Meziane", "Sara Meziane", "سارة مزيان"),
            "mahdi" => self.n("Mahdi Haddad", "Mahdi Haddad", "مهدي حداد"),
            "imane" => self.n("Imane Cherif", "Imane Cherif", "إيمان شريف"),
            _ => self.n("Lina Kaci", "Lina Kaci", "لينا قاسي"),
        }
    }
    fn named(self, id: &str) -> Value {
        json!({ "id": id, "name": self.who(id) })
    }
    fn workshop(self) -> &'static str {
        self.n("Embedded Systems", "Systèmes embarqués", "الأنظمة المدمجة")
    }
    fn blink(self) -> &'static str {
        self.n(
            "Blink the LED",
            "Faire clignoter la LED",
            "تشغيل الصمام الضوئي",
        )
    }
    fn button(self) -> &'static str {
        self.n("LED and button", "LED et bouton", "الصمام والزر")
    }
    fn tmp(self) -> &'static str {
        self.n(
            "Read the TMP102 over I2C",
            "Lire le TMP102 en I2C",
            "قراءة TMP102 عبر I2C",
        )
    }
    fn buzzer(self) -> &'static str {
        self.n(
            "Pick a buzzer and wire it",
            "Choisir un buzzer et le câbler",
            "اختر جرسا ووصّله",
        )
    }
    fn alert(self) -> &'static str {
        self.n("The alert system", "Le système d’alerte", "نظام الإنذار")
    }
    fn uart(self) -> Value {
        text(self.n(
            "Print the temperature on UART once a second.",
            "Affiche la température sur l’UART une fois par seconde.",
            "اعرض درجة الحرارة على UART كل ثانية.",
        ))
    }
    fn hub(self) -> Value {
        json!({ "link": "https://github.com/wameedh/embedded-systems", "name": "wameedh/embedded-systems" })
    }
    fn pdf(self, name: &str, pages: u32) -> Value {
        json!({ "file": name, "name": name, "mime": "application/pdf", "pages": pages, "size": 900_000 })
    }
    fn code(self, name: &str, size: u32) -> Value {
        json!({ "file": name, "name": name, "mime": "text/x-csrc", "size": size })
    }
    fn starter(self) -> Value {
        let name = self.n(
            "main.c to start from",
            "main.c pour commencer",
            "main.c للانطلاق",
        );
        with(self.code("main.c", 2_000), json!({ "name": name }))
    }
    fn mine(self) -> Value {
        json!([
            { "file": "m", "name": "main.c", "mime": "text/x-csrc", "size": 4_000 },
            { "file": "s", "name": "serial-monitor.jpg", "mime": "image/jpeg", "size": 1_200_000 },
        ])
    }

    fn team(self, more: Value) -> Value {
        with(
            json!({ "id": "t4", "n": 4, "grp": "A", "job": self.alert(), "mentor": self.named("nour") }),
            more,
        )
    }
    fn line(self, n: u32, state: &str) -> Value {
        match n {
            1 => {
                json!({ "id": "1", "n": 1, "title": self.blink(), "session": "s1", "state": state, "due": "2026-12-09T23:59" })
            }
            2 => {
                json!({ "id": "2", "n": 2, "title": self.button(), "session": "s1", "state": state, "due": "2026-12-10T20:00", "at": "2026-12-10T19:02" })
            }
            _ => {
                json!({ "id": "3", "n": 3, "title": self.tmp(), "session": "s2", "state": state, "due": "2026-12-12T23:59" })
            }
        }
    }
    fn session(self, n: u32) -> Value {
        match n {
            1 => json!({ "id": "s1", "n": 1, "day": "2026-12-08", "starts": "14:00", "begun": true,
                "title": self.n("Blink: GPIO and clocks", "Blink : GPIO et horloges", "الوميض: GPIO والساعات") }),
            2 => {
                json!({ "id": "s2", "n": 2, "day": "2026-12-10", "starts": "14:00", "room": "A103", "begun": true,
                "title": self.n("I2C and a temperature sensor", "I2C et un capteur de température", "I2C ومستشعر حرارة") })
            }
            _ => {
                json!({ "id": "s3", "n": 3, "day": "2026-12-13", "starts": "14:00", "room": "Lab B12", "begun": false,
                "title": self.n("A small project", "Un petit projet", "مشروع صغير") })
            }
        }
    }

    fn space(self, state: &str) -> Space {
        let mut v = json!({
            "id": "w", "name": self.workshop(), "slug": "embedded-systems", "now": NOW,
            "repo": "https://github.com/wameedh/embedded-systems",
            "sessions": [self.session(1), self.session(2), self.session(3)],
            "tasks": [self.line(1, "done"), self.line(2, "handed"), self.line(3, "open")],
        });
        let more = match state {
            "reopened" => json!({ "tasks": [self.line(1, "done"),
                with(self.line(2, "reopened"), json!({ "until": "2026-12-14T23:59", "reopened_by": self.who("lina") })),
                self.line(3, "handed")] }),
            "allin" => {
                json!({ "tasks": [self.line(1, "done"), self.line(2, "handed"), self.line(3, "handed")] })
            }
            "overdue" => json!({ "tasks": [self.line(1, "done"), self.line(2, "closed"),
                with(self.line(3, "overdue"), json!({ "due": "2026-12-11T12:00" }))] }),
            "nosessions" => json!({ "sessions": [], "tasks": [] }),
            "long" => json!({
                "name": self.n("Embedded Systems with STM32, from the first blink to a weather station that reports by radio",
                    "Systèmes embarqués avec STM32, du premier clignotement à une station météo qui envoie ses mesures par radio",
                    "الأنظمة المدمجة مع STM32، من أول وميض إلى محطة أرصاد ترسل قياساتها عبر الراديو") }),
            "runs" => {
                json!({ "runs": true, "tasks": [self.line(1, "closed"), self.line(2, "closed"), self.line(3, "open")] })
            }
            s if s.starts_with("mentor")
                || s.starts_with("person")
                || s.starts_with("job")
                || s.starts_with("check") =>
            {
                json!({
                "runs": true, "mentors": [self.team(json!({ "to_check": 2 }))],
                "tasks": [self.line(1, "closed"), self.line(2, "closed"), self.line(3, "open")] })
            }
            s if s.starts_with("team") => json!({ "team": self.team(json!({})) }),
            _ => json!({}),
        };
        v = with(v, more);
        of(v)
    }

    fn session_page(self, state: &str) -> Value {
        let mut v = with(
            self.session(2),
            json!({
                "workshop": "w", "name": self.workshop(),
                "body": text(self.n(
                    "The TMP102 answers at 0x48. Read register 0 and multiply by 0.0625 to get °C.",
                    "Le TMP102 répond à 0x48. Lis le registre 0 et multiplie par 0,0625 pour obtenir des °C.",
                    "يجيب TMP102 على 0x48. اقرأ المسجل 0 واضرب في 0.0625 لتحصل على °C.")),
                "files": [
                    self.pdf(self.n("Session 2 slides", "Diapos de la séance 2", "شرائح الحصة 2"), 31),
                    self.code("i2c_tmp102.c", 4_000),
                    self.pdf(self.n("TMP102 datasheet", "Fiche technique du TMP102", "ورقة بيانات TMP102"), 31),
                    self.hub(),
                ],
                "tasks": [self.line(3, "open")],
            }),
        );
        if state == "sessionempty" {
            v = with(v, json!({ "body": [], "files": [], "tasks": [] }));
        }
        v
    }

    fn task_page(self, state: &str) -> TaskPage {
        let line = self.line(3, "open");
        let late = json!({ "at": "2026-12-13T08:12", "late": true });
        let work = |more: Value| {
            let note = self.n(
                "Works at 100 kHz, not yet at 400 kHz.",
                "Marche à 100 kHz, pas encore à 400 kHz.",
                "يعمل على 100 kHz، ليس بعد على 400 kHz.",
            );
            with(json!({ "files": self.mine(), "note": note }), more)
        };
        let v = with(
            line,
            json!({
                "workshop": "w", "name": self.workshop(), "now": NOW, "session_n": 2, "may": true,
                "body": self.uart(),
                "files": [self.pdf(self.n("TMP102 wiring diagram", "Schéma de câblage du TMP102", "مخطط توصيل TMP102"), 1), self.starter()],
            }),
        );
        let checked = json!({ "done_by": self.who("lina"), "done_at": "2026-12-13T10:20",
            "comment": self.n("Clean code. Try 400 kHz next.", "Code propre. Essaie 400 kHz ensuite.", "كود نظيف. جرّب 400 kHz بعد ذلك.") });
        let more = match state {
            "taskhanded" => {
                json!({ "state": "handed", "may": false, "at": "2026-12-11T21:05", "work": work(json!({})) })
            }
            "tasklate" => with(
                json!({ "state": "handed", "may": false, "work": work(json!({})) }),
                late,
            ),
            "taskdone" => {
                json!({ "state": "done", "may": false, "at": "2026-12-11T21:05", "done_at": "2026-12-13T10:20", "work": work(checked) })
            }
            "taskclosed" => json!({ "state": "closed", "may": false }),
            "taskoverdue" => json!({ "state": "overdue", "due": "2026-12-11T12:00" }),
            "taskreopened" => {
                json!({ "state": "reopened", "until": "2026-12-14T23:59", "reopened_by": self.who("lina") })
            }
            "taskteam" | "taskteamfiles" | "taskteamhanded" => {
                let handed = state == "taskteamhanded";
                let work = if handed {
                    work(json!({ "by": self.who("sara") }))
                } else {
                    Value::Null
                };
                json!({ "id": "5", "n": null, "title": self.buzzer(), "for_team": true, "team": self.team(json!({})),
                    "session": null, "session_n": null, "due": "2026-12-18T23:59",
                    "state": if handed { "handed" } else { "open" }, "at": handed.then_some("2026-12-16T20:10"),
                    "may": !handed, "work": work })
            }
            _ => json!({}),
        };
        of(with(v, more))
    }

    fn team_line(self, id: &str) -> Value {
        match id {
            "5" => {
                json!({ "id": "5", "title": self.buzzer(), "team": self.team(json!({})), "state": "open", "due": "2026-12-18T23:59" })
            }
            _ => {
                json!({ "id": "6", "title": self.n("The alert works at 30 °C", "L’alerte marche à 30 °C", "الإنذار يعمل عند 30 °C"),
                "team": self.team(json!({})), "state": "open", "due": "2026-12-20T23:59" })
            }
        }
    }
    fn team_files(self) -> Value {
        json!([
            self.pdf(
                self.n(
                    "Buzzer and LED wiring",
                    "Câblage du buzzer et de la LED",
                    "توصيل الجرس والصمام"
                ),
                2
            ),
            with(
                self.code("alert.c", 3_000),
                json!({ "name": self.n("alert.c to start from", "alert.c pour commencer", "alert.c للانطلاق") })
            ),
        ])
    }
    fn job(self) -> Value {
        text(self.n(
            "Sound the buzzer when the room passes 30 °C, and log each alert over UART.",
            "Fais sonner le buzzer quand la salle dépasse 30 °C, et note chaque alerte sur l’UART.",
            "شغّل الجرس عندما تتجاوز القاعة 30 °C، وسجّل كل إنذار عبر UART.",
        ))
    }

    fn my_people(self, state: &str) -> MyPeople {
        let f = |id: &str, did: u32, missed: Vec<u32>| {
            let mut v = with(
                self.named(id),
                json!({ "tasks": 4, "did": did, "missed": missed }),
            );
            if state == "mentorsigned" {
                v = with(
                    v,
                    json!({ "signed_at": "2026-12-18T18:20", "signed_by": self.who("nour") }),
                );
            }
            v
        };
        let v = json!({
            "workshop": "w", "name": self.workshop(), "now": NOW, "team": self.team(json!({ "to_check": 2 })),
            "body": self.job(), "files": self.team_files(),
            "tasks": [
                with(self.team_line("5"), json!({ "of": 3, "handed": 2, "to_check": 2, "may_edit": true })),
                with(self.team_line("6"), json!({ "of": 3, "may_edit": true })),
            ],
            "people": [f("amina", 3, vec![]), f("sara", 2, vec![2]), f("imane", 3, vec![])],
        });
        of(match state {
            "mentorgroup" => with(
                v,
                json!({ "team": null, "grp": { "id": "a", "name": "A" }, "body": [], "files": [] }),
            ),
            "mentornojob" => with(
                v,
                json!({ "team": self.team(json!({ "job": null })), "body": [], "files": [], "tasks": [] }),
            ),
            _ => v,
        })
    }

    fn person(self, state: &str) -> Value {
        let t = |line: Value| with(line, json!({ "who": "sara" }));
        let v = json!({
            "workshop": "w", "name": self.workshop(), "id": "sara", "person": self.who("sara"),
            "team": self.team(json!({})), "tasks_n": 4, "did": 2, "missed": [2],
            "tasks": [t(self.line(1, "done")), t(self.line(2, "handed")), t(self.line(3, "open")), t(self.team_line("5"))],
        });
        if state == "personsigned" {
            return with(
                v,
                json!({ "signed_at": "2026-12-18T18:20", "signed_by": self.who("nour") }),
            );
        }
        v
    }

    fn tasks(self, state: &str) -> Tasks {
        let everyone = |n: u32, more: Value| {
            with(
                with(
                    self.line(n, "open"),
                    json!({ "scope": "all", "counts": true, "of": 58, "may_edit": true }),
                ),
                more,
            )
        };
        let all = json!([
            everyone(1, json!({ "handed": 55, "done": 52 })),
            everyone(2, json!({ "state": "closed", "handed": 47, "done": 40 })),
            everyone(3, json!({ "handed": 31, "to_check": 9, "done": 22, "body": self.uart(), "files": [self.starter(), self.hub()] })),
            { "id": "4", "title": self.n("Extra: the alert pin", "En plus : la broche d’alerte", "إضافي: طرف الإنذار"),
              "scope": "people", "to": ["amina", "rayan", "nour"], "names": [self.who("amina"), self.who("rayan"), self.who("nour")],
              "due": "2026-12-14T23:59", "state": "open", "of": 3, "may_edit": true },
            { "id": "5", "title": self.n("Pick a sensor", "Choisir un capteur", "اختر مستشعرا"), "scope": "teams", "to": ["t4"],
              "by": self.who("nour"), "state": "open", "of": 1, "may_edit": true },
        ]);
        let people: Vec<Value> = [
            "amina", "rayan", "karim", "nour", "walid", "rania", "sara", "mahdi",
        ]
        .map(|p| self.named(p))
        .into();
        of(json!({
            "id": "w", "name": self.workshop(), "now": NOW, "may_all": true,
            "groups": [{ "id": "a", "name": "A" }, { "id": "b", "name": "B" }],
            "teams": [self.team(json!({})), { "id": "t2", "n": 2, "grp": "B" }],
            "sessions": [self.session(1), self.session(2), self.session(3)],
            "people": people, "tasks": if state == "empty" { json!([]) } else { all },
        }))
    }

    fn hands(self, state: &str) -> HandIns {
        let one = |id: &str, state: &str, at: &str| json!({ "who": id, "name": self.who(id), "people": [id], "state": state, "at": (!at.is_empty()).then_some(at) });
        let team = |n: u32, state: &str, by: &str, at: &str| {
            json!({ "who": format!("t{n}"), "team": { "id": format!("t{n}"), "n": n }, "people": [by], "state": state,
            "by": self.who(by), "at": (!at.is_empty()).then_some(at) })
        };
        let v = with(
            self.line(3, "open"),
            json!({
                "workshop": "w", "name": self.workshop(), "now": NOW, "may_edit": true, "of": 58, "handed": 31, "to_check": 9, "done": 22,
                "list": [
                    one("amina", "handed", "2026-12-11T21:05"), one("rayan", "handed", "2026-12-11T22:14"),
                    one("nour", "handed", "2026-12-12T08:40"), one("walid", "handed", "2026-12-12T11:02"),
                    with(one("rania", "done", "2026-12-11T19:30"), json!({ "done_at": "2026-12-12T09:00" })),
                    one("sara", "open", ""),
                    with(one("karim", "reopened", ""), json!({ "until": "2026-12-14T23:59" })), one("mahdi", "open", ""),
                ],
            }),
        );
        of(match state {
            "teams" => with(
                v,
                json!({ "id": "5", "n": null, "for_team": true, "session": null, "due": null,
                "title": self.n("Pick a sensor", "Choisir un capteur", "اختر مستشعرا"), "of": 10, "handed": 3, "to_check": 2, "done": 1,
                "list": [team(4, "handed", "sara", "2026-12-16T20:10"), team(2, "handed", "mahdi", "2026-12-17T09:02"),
                    team(1, "done", "karim", "2026-12-15T12:00"), team(3, "open", "rania", "")] }),
            ),
            "empty" => with(
                v,
                json!({ "handed": 0, "to_check": 0, "done": 0, "list": [one("sara", "open", ""), one("mahdi", "open", "")] }),
            ),
            "checked" => with(
                v,
                json!({ "handed": 22, "to_check": 0, "list": [one("rania", "done", "2026-12-11T19:30"), one("sara", "open", "")] }),
            ),
            "closed" | "menuclosed" | "missing" => with(
                v,
                json!({ "state": "closed", "closed_at": "2026-12-12T23:59" }),
            ),
            _ => v,
        })
    }
    fn hand_in(self, state: &str) -> Value {
        let p: Value = serde_json::to_value(self.task_page(match state {
            "late" => "tasklate",
            "onedone" | "checkdone" => "taskdone",
            _ => "taskhanded",
        }))
        .unwrap_or_default();
        let who = if state == "notin" { "sara" } else { "amina" };
        let v = with(
            p,
            json!({ "who": who, "person": self.who(who), "people": [who], "team": null }),
        );
        match state {
            "notin" => with(v, json!({ "state": "closed", "at": null, "work": null })),
            "teams" => with(
                v,
                json!({ "who": "t4", "person": null, "for_team": true, "team": { "id": "t4", "n": 4 } }),
            ),
            _ => v,
        }
    }
}

fn work_acts() -> WorkActs {
    WorkActs {
        attach: nothing(),
        link: nothing(),
        remove: nothing(),
        hand_in: nothing(),
    }
}

fn hand_acts(form: HandsForm) -> HandActs {
    HandActs {
        open_one: Callback::new(move |who| form.one.set(Some(who))),
        done: nothing(),
        ask: nothing(),
        close: nothing(),
        edit: nothing(),
        email: nothing(),
        task: nothing(),
        open: nothing(),
        retry: nothing(),
        back: nothing(),
    }
}

fn load<T: DeserializeOwned>(state: &str, at: &str, v: Value) -> Load<T> {
    match state.strip_prefix(at) {
        Some("loading") => Load::Loading,
        Some("error") => Load::Error("D-503".into()),
        _ => Load::Ready(of(v)),
    }
}

/// A file of the work, half sent when `going` says so.
fn sent(name: &str, size: u64) -> Attached {
    Attached {
        file: Some(name.into()),
        name: Some(name.into()),
        size: Some(size),
        ..Attached::default()
    }
}

fn framed(
    selected: &'static str,
    screen: impl Fn(bool) -> AnyView + Copy + Send + Sync + 'static,
) -> impl IntoView {
    let pc = use_pc();
    view! {
        <Show when=move || pc.get() fallback=move || view! { <div class="edit-phone">{screen(true)}</div> }>
            <PcShell expanded=RwSignal::new(true)
                tools=Signal::stored(vec![Tool::WorkshopManagement, Tool::CheckIn])
                selected=RwSignal::new(selected)>{screen(false)}</PcShell>
        </Show>
    }
}

/// `#learn-…`: the space, a session, a task, the team, and what mentors see.
#[component]
pub fn LearnPreview(#[prop(into)] state: String) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let lang = ui.lang.get_untracked();
    let w = Words(lang);
    let s = state.as_str();
    let pages = Pages::new();
    pages.space.set(match s {
        "loading" => Load::Loading,
        "error" => Load::Error("D-503".into()),
        _ => Load::Ready(w.space(s)),
    });
    pages.session.set(load(s, "session", w.session_page(s)));
    pages.task.set(match s {
        "taskloading" => Load::Loading,
        "taskerror" => Load::Error("D-503".into()),
        _ => Load::Ready(w.task_page(s)),
    });
    pages.team.set(match s {
        "teamloading" => Load::Loading,
        "teamerror" => Load::Error("D-503".into()),
        _ => {
            let none = s == "teamnojob";
            let mut v = json!({
                "team": w.team(json!({})), "workshop": "w", "body": w.job(), "files": w.team_files(),
                "people": [w.named("amina"), w.named("sara"), w.named("imane")],
                "tasks": [with(w.team_line("5"), json!({ "for_team": true })), w.team_line("6")],
            });
            if none {
                v = with(v, json!({ "team": w.team(json!({ "job": null })), "body": [], "files": [], "tasks": [] }));
            }
            Load::Ready(of(v))
        }
    });
    let people = w.my_people(s);
    pages.people.set(match s {
        "mentorloading" => Load::Loading,
        "mentorerror" => Load::Error("D-503".into()),
        "mentornone" => Load::Ready(MyPeople {
            name: w.workshop().into(),
            ..MyPeople::default()
        }),
        _ => Load::Ready(people.clone()),
    });
    pages.person.set(load(s, "person", w.person(s)));

    // The work being put together.
    let work = pages.work;
    let ready = [
        "taskfiles",
        "taskask",
        "tasknotsent",
        "taskhanding",
        "taskoffline",
        "taskteamfiles",
        "taskstopped",
        "tasksending",
    ];
    if ready.contains(&s) {
        work.files.files.set(Vec::new());
        work.files.add(sent("main.c", 4_000), Going::There);
        work.files
            .add(sent("serial-monitor.jpg", 1_200_000), Going::There);
    }
    match s {
        "tasksending" => {
            work.files
                .add(sent("tmp102-reading.mp4", 8_000_000), Going::Sending(40));
        }
        "taskstopped" => {
            work.files
                .add(sent("tmp102-reading.mp4", 8_000_000), Going::NotSent);
            work.failed
                .set(Some(stopped(lang, "tmp102-reading.mp4", "F-500")));
        }
        "tasktoobig" => work
            .failed
            .set(Some(over(lang, "tmp102-reading.mp4", 100_000_000))),
        "tasknotsent" => {
            let said = failed(lang, "ls-hand-failed", "", "D-500");
            work.failed.set(Some(said));
        }
        "taskhanding" => work.handing.set(true),
        "taskask" => work.asking.set(true),
        "taskadd" => work.adding.set(true),
        "tasklink" => work.typed_link("", false),
        "tasklinkbad" => work.typed_link("github.com/wameedh", true),
        _ => {}
    }

    let hands = HandsForm::new();
    hands.list.set(Load::Ready({
        let mut l = w.hands("teams");
        l.task.for_team = false;
        l.task.title = w.buzzer().into();
        l.task.team = people.team.clone();
        (l.of, l.handed, l.to_check, l.done) = (3, 2, 2, 0);
        l.list = of(json!([
            { "who": "amina", "name": w.who("amina"), "people": ["amina"], "state": "handed", "at": "2026-12-16T20:10" },
            { "who": "imane", "name": w.who("imane"), "people": ["imane"], "state": "handed", "at": "2026-12-17T09:02" },
            { "who": "sara", "name": w.who("sara"), "people": ["sara"], "state": "open" },
        ]));
        l
    }));
    hands.page.set(Load::Ready(of(w.hand_in(s))));
    let path = match s {
        _ if s.starts_with("session") => vec![Learn::Session("s2".into())],
        "taskteam" | "taskteamfiles" | "taskteamhanded" => vec![Learn::Task("5".into())],
        _ if s.starts_with("task") => vec![Learn::Task("3".into())],
        _ if s.starts_with("team") => vec![Learn::Team("t4".into())],
        "mentorspace" => vec![],
        "mentorgroup" => vec![Learn::MyGroup("a".into())],
        "mentorhands" => vec![Learn::HandIns("5".into())],
        "checkone" | "checkdone" => vec![Learn::HandIn("5".into(), "amina".into())],
        _ if s.starts_with("mentor") || s.starts_with("job") => vec![Learn::MyTeam("t4".into())],
        _ if s.starts_with("person") => vec![Learn::Person("sara".into())],
        _ => vec![],
    };
    pages.path.set(path);
    let job = JobForm::new();
    job.fill(&people);
    if s.starts_with("job") {
        job.open.set(true);
        job.saving.set(s == "jobsaving");
        job.failed
            .set((s == "jobnotsaved").then(|| failed(lang, "mt-job-failed", "", "D-500")));
        if s == "jobnotitle" {
            job.title.set(String::new());
            job.tried.set(true);
        }
    }
    let signing = RwSignal::new(match s {
        "mentorsigning" => Some(Signing {
            name: crate::screens::task_words::team_name(
                lang,
                &people.team.clone().unwrap_or_default(),
            ),
            people: vec!["amina".into(), "sara".into(), "imane".into()],
        }),
        "personsigning" => Some(Signing {
            name: w.who("sara").into(),
            people: vec!["sara".into()],
        }),
        _ => None,
    });
    let not_signed = RwSignal::new(
        ["mentornotsigned", "personnotsigned"]
            .contains(&s)
            .then(|| failed(lang, "mt-sign-failed", "", "D-500")),
    );
    let offline = [
        "offline",
        "sessionoffline",
        "taskoffline",
        "teamoffline",
        "mentoroffline",
        "personoffline",
    ]
    .contains(&s);

    let go = Callback::new(move |at: Learn| pages.path.update(|p| p.push(at)));
    let acts = Acts {
        go,
        pick: Callback::new(move |at: Learn| pages.path.set(vec![at])),
        back: Callback::new(move |()| {
            pages.path.update(|p| {
                p.pop();
            })
        }),
        retry: nothing(),
        open: nothing(),
        open_session: nothing(),
        work: work_acts(),
        text: None,
    };
    let team = TeamActs {
        person: Callback::new(move |p| go.run(Learn::Person(p))),
        hand_ins: Callback::new(move |t| go.run(Learn::HandIns(t))),
        hand_in: Callback::new(move |(t, p)| go.run(Learn::HandIn(t, p))),
        new_task: nothing(),
        edit_job: Callback::new(move |()| job.open.set(true)),
        sign: Callback::new(move |x| signing.set(Some(x))),
        undo: Callback::new(move |()| signing.set(None)),
        unsign: nothing(),
        email: nothing(),
        open: nothing(),
        retry: nothing(),
        back: acts.back,
        attach: nothing(),
        save_job: nothing(),
    };
    let check = HandActs {
        back: acts.back,
        ..hand_acts(hands)
    };
    let others = Callback::new(move |(at, phone): (Learn, bool)| {
        match at {
        Learn::MyTeam(_) | Learn::MyGroup(_) => view! {
            <MyTeamView state=pages.people signing=signing failed=not_signed acts=team offline=offline phone=phone />
        }
        .into_any(),
        Learn::Person(_) => view! {
            <PersonView state=pages.person signing=signing failed=not_signed acts=team offline=offline phone=phone />
        }
        .into_any(),
        Learn::HandIns(_) => view! {
            <HandList form=hands acts=check tasks=Vec::new() team=true offline=offline phone=phone />
        }
        .into_any(),
        Learn::HandIn(..) => view! { <HandInView form=hands acts=check task=true offline=offline phone=phone /> }.into_any(),
        _ => ().into_any(),
    }
    });
    let changed = job.changed();
    let over = Callback::new(move |phone: bool| {
        job.open.get().then(|| {
            let leaving = Leaving::page(job.open, changed, job.saving.into());
            view! { <JobEditor form=job acts=team leaving=leaving offline=offline phone=phone /> }
                .into_any()
        })
    });
    let name = pages.space.with_untracked(|x| match x {
        Load::Ready(x) => x.name.clone(),
        _ => w.workshop().into(),
    });
    let name = Signal::stored(name);
    framed("workshops", move |phone| {
        view! { <LearningScreen name=name pages=pages acts=acts offline=offline others=others over=over phone=phone /> }.into_any()
    })
}

/// `#hands-…`: P3.05, in Workshop management.
#[component]
pub fn HandsPreview(#[prop(into)] state: String) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let lang = ui.lang.get_untracked();
    let w = Words(lang);
    let s = state.as_str();
    let pc = use_pc().get_untracked();
    let form = HandsForm::new();
    form.list.set(match s {
        "loading" => Load::Loading,
        "error" => Load::Error("D-503".into()),
        _ => Load::Ready(w.hands(s)),
    });
    form.tab.set(
        match s {
            "done" => "done",
            "missing" => "missing",
            _ => "check",
        }
        .into(),
    );
    let detail = [
        "one",
        "late",
        "comment",
        "notdone",
        "onedone",
        "notin",
        "notopened",
        "offline",
        "saving",
        "reopen",
    ]
    .contains(&s);
    let beside = pc
        && ![
            "loading", "error", "empty", "checked", "missing", "done", "select",
        ]
        .contains(&s);
    if detail || beside {
        form.one.set(Some(
            match s {
                "teams" => "t4",
                "notin" => "sara",
                _ => "amina",
            }
            .into(),
        ));
        form.page.set(Load::Ready(of(w.hand_in(s))));
    }
    if ["comment", "notdone", "saving"].contains(&s) {
        form.comment.set(
            w.n(
                "Clean code. Try 400 kHz next.",
                "Code propre. Essaie 400 kHz ensuite.",
                "كود نظيف. جرّب 400 kHz بعد ذلك.",
            )
            .into(),
        );
    }
    form.saving.set(s == "saving");
    form.failed.set(match s {
        "notdone" => Some(failed(lang, "hi-done-failed", "", "D-500")),
        "notopened" => Some(failed(lang, "hi-file-not", "main.c", "F-404")),
        _ => None,
    });
    form.menu.set(["menu", "menuclosed"].contains(&s));
    form.closing.set(s == "close");
    if s == "select" {
        form.picking.set(true);
        form.picked
            .set(vec!["amina".into(), "sara".into(), "walid".into()]);
    }
    let re = form.reopen;
    re.day.set("2026-12-14".into());
    re.list.set(Load::Ready(w.hands("full").list));
    match s {
        "reopen" => {
            re.only.set(Some((
                w.n("Amina", "Amina", "أمينة").into(),
                vec!["amina".into()],
            )));
            re.open.set(true);
        }
        "reopenall" => re.open.set(true),
        "reopensome" | "reopennotsaved" => {
            re.how.set("some".into());
            re.picked.set(vec!["karim".into(), "sara".into()]);
            re.failed.set(
                (s == "reopennotsaved").then(|| failed(lang, "hi-reopen-failed", "", "D-500")),
            );
            re.open.set(true);
        }
        _ => {}
    }
    let acts = hand_acts(form);
    let names: Vec<SelectOption> = w
        .tasks("full")
        .tasks
        .iter()
        .map(|t| SelectOption {
            value: t.id.clone(),
            label: crate::screens::task_words::named(lang, t.n, &t.title),
        })
        .collect();
    let names = Signal::stored(names);
    let offline = s == "offline";
    view! {
        {framed("workshop-management", move |phone| {
            view! { <HandsScreen form=form acts=acts tasks=names offline=offline phone=phone /> }.into_any()
        })}
        <ReopenSheet form=re on_reopen=nothing() />
    }
}

/// `#wtasks-…`: P3.04, a workshop's tasks and a task's editor.
#[component]
pub fn WorkshopTasksPreview(#[prop(into)] state: String) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let lang = ui.lang.get_untracked();
    let w = Words(lang);
    let s = state.as_str();
    let all = w.tasks(s);
    let list = RwSignal::new(match s {
        "loading" => Load::Loading,
        "error" => Load::Error("D-503".into()),
        _ => Load::Ready(all.clone()),
    });
    let (ordering, menu) = (RwSignal::new(s == "order"), RwSignal::new(s == "menu"));
    let not_ordered =
        RwSignal::new((s == "notordered").then(|| failed(lang, "te-order-failed", "", "D-500")));
    let form = TaskForm::new();
    let is_list = [
        "full",
        "empty",
        "loading",
        "error",
        "offline",
        "menu",
        "order",
        "notordered",
    ]
    .contains(&s);
    if !is_list {
        let mut task = all.tasks.get(2).cloned().unwrap_or_default();
        match s {
            "new" | "newteams" => {
                task = Task {
                    session: Some("s2".into()),
                    counts: true,
                    ..Task::default()
                };
            }
            "closed" => {
                task.state = wameedh_supa::learning::State::Closed;
                task.closed_at = Some("2026-12-11T18:00".into());
                task.closed_by = Some(w.who("lina").into());
            }
            _ => {}
        }
        form.of.set(match s {
            "editloading" => Load::Loading,
            "editerror" => Load::Error("D-503".into()),
            _ => Load::Ready(all.clone()),
        });
        form.fill(&all, &task);
        match s {
            "people" | "addpeople" => {
                form.scope.set("people".into());
                form.people.set(
                    ["amina", "rayan", "nour"]
                        .map(|p| Named {
                            id: p.into(),
                            name: w.who(p).into(),
                        })
                        .into(),
                );
                form.adding.set(s == "addpeople");
            }
            "groups" | "nogroups" => form.scope.set("groups".into()),
            "newteams" => form.scope.set("teams".into()),
            "notitle" => form.title.set(String::new()),
            "delete" => form.deleting.set(true),
            _ => {}
        }
        form.tried.set(["notitle", "nogroups"].contains(&s));
        form.saving.set(s == "saving");
        form.failed
            .set((s == "notsaved").then(|| failed(lang, "te-failed", "", "D-500")));
        form.open.set(true);
    }
    let offline = ["offline", "editoffline"].contains(&s);
    let acts = TasksActs {
        open: nothing(),
        new: nothing(),
        order: nothing(),
        retry: nothing(),
        back: nothing(),
    };
    let editor = EditorActs {
        attach: nothing(),
        save: nothing(),
        delete: nothing(),
        close: nothing(),
        reopen: nothing(),
        retry: nothing(),
    };
    let changed = form.changed();
    let at = Signal::stored(offline.then(|| "09:12".to_string()));
    framed("workshop-management", move |phone| {
        if is_list {
            view! {
                <TasksScreen state=list ordering=ordering menu=menu failed=not_ordered acts=acts offline=offline loaded_at=at phone=phone />
            }
            .into_any()
        } else {
            let leaving = Leaving::page(form.open, changed, form.saving.into());
            view! { <TaskEditor form=form acts=editor leaving=leaving offline=offline phone=phone /> }.into_any()
        }
    })
}
