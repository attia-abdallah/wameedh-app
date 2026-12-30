//! Debug addresses of Meetings: Figma's (407:50271), on Tue 16 Dec 2026, and every state of
//! the list, a meeting, its report and its form.

use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::meetings::*;
use wameedh_supa::people::FoundPerson;
use wameedh_supa::tasks::{TaskFile, Who};
use wameedh_supa::text::Block;

use crate::app::Ui;
use crate::screens::contact_form::Sent;
use crate::screens::meeting::{Acts as MeetingActs, Desk, Meeting};
use crate::screens::meeting_form::{MeetingForm, MeetingFormPage};
use crate::screens::meetings::{Acts, Look, Meetings};
use crate::screens::shell::{PcShell, Tool, use_pc};
use crate::shared::load::Load;

fn nothing<T: 'static>() -> Callback<T> {
    Callback::new(|_| ())
}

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
            ("Meriem Kaci", "مريم قاسي"),
            ("Yanis Amrani", "يانيس عمراني"),
            ("Abdallah Attia", "عبد الله عطية"),
            ("Bilal Haddad", "بلال حداد"),
            ("Amina Belkacem", "أمينة بلقاسم"),
            ("Dr. Karim Benali", "د. كريم بن علي"),
            ("Nour Hamidi", "نور حميدي"),
            ("Lina Saadi", "لينا سعدي"),
            ("Rami Ziani", "رامي زياني"),
            ("Sofiane Amrani", "سفيان عمراني"),
        ][i];
        self.n(en, en, ar)
    }

    fn who(&self, i: usize) -> Option<Who> {
        Some(Who {
            id: i.to_string(),
            name: self.name(i),
        })
    }

    fn blocks(&self, json: &str) -> Vec<Block> {
        serde_json::from_str(json).unwrap_or_default()
    }

    fn row(&self, id: &str, title: usize, day: &str, time: &str, place: usize, n: u32) -> Row {
        let title = [
            self.n("Board meeting", "Réunion du bureau", "اجتماع المكتب"),
            self.n("Media team", "Équipe médias", "فريق الإعلام"),
            self.n("Roboko team", "Équipe Roboko", "فريق Roboko"),
        ][title]
            .clone();
        let place = [
            self.n("club room", "salle du club", "قاعة النادي"),
            self.n("room B12", "salle B12", "القاعة B12"),
        ][place]
            .clone();
        Row {
            id: id.into(),
            title,
            day: day.into(),
            time: time.into(),
            place,
            invited: n,
            names: vec![self.name(0)],
            words: "Oran bus printer".into(),
            ..Row::default()
        }
    }

    fn lists(&self, state: &str) -> Lists {
        let told = |r: Row, by: usize| Row {
            reported: true,
            report_by: Some(self.name(by)),
            ..r
        };
        if state == "none" {
            return Lists {
                call: true,
                ..Lists::default()
            };
        }
        Lists {
            call: state != "guest",
            upcoming: vec![
                self.row("m1", 0, "2026-12-20", "18:00", 0, 10),
                self.row("m2", 1, "2026-12-23", "13:00", 1, 14),
            ],
            history: vec![
                told(self.row("m3", 0, "2026-12-14", "18:00", 0, 10), 0),
                self.row("m4", 1, "2026-12-03", "13:00", 1, 14),
                told(self.row("m5", 0, "2026-11-16", "18:00", 0, 10), 0),
                told(self.row("m6", 2, "2026-11-10", "17:00", 0, 6), 6),
            ],
        }
    }

    fn page(&self, state: &str) -> Page {
        let told = matches!(state, "saved" | "read" | "see" | "guestread" | "notpdf");
        let closed = matches!(state, "closed" | "closedguest");
        let mut row = self.row("m3", 0, "2026-12-14", "18:00", 0, 10);
        row.place = self.n("Club room", "Salle du club", "قاعة النادي");
        row.reported = told;
        row.report_by = told.then(|| self.name(0));
        row.closed = closed;
        if state == "long" {
            row.title = self.n(
                "The meeting about the Roboko trip, the open day and what is left of the year’s budget",
                "La réunion sur le voyage Roboko, la journée portes ouvertes et ce qui reste du budget de l’année",
                "اجتماع حول رحلة Roboko واليوم المفتوح وما تبقّى من ميزانية السنة",
            );
        }
        let coming = state == "coming";
        if coming {
            row.day = "2026-12-20".into();
        }
        let programme = self.blocks(&self.n(
            r#"[{"k":"ol","items":[[{"t":"Embedded Systems results"}],[{"t":"Roboko trip budget"}],[{"t":"3D printer rules"}]]}]"#,
            r#"[{"k":"ol","items":[[{"t":"Résultats d’Embedded Systems"}],[{"t":"Budget du voyage Roboko"}],[{"t":"Règles de l’imprimante 3D"}]]}]"#,
            r#"[{"k":"ol","items":[[{"t":"نتائج Embedded Systems"}],[{"t":"ميزانية رحلة Roboko"}],[{"t":"قواعد الطابعة ثلاثية الأبعاد"}]]}]"#,
        ));
        let bus = self.blocks(&self.n(
            r#"[{"k":"table","rows":[[[{"t":"Bus"}],[{"t":"Price"}]],[[{"t":"Algiers, return"}],[{"t":"2,400 DA"}]],[[{"t":"Oran, return"}],[{"t":"6,800 DA"}]]]}]"#,
            r#"[{"k":"table","rows":[[[{"t":"Bus"}],[{"t":"Prix"}]],[[{"t":"Alger, aller-retour"}],[{"t":"2 400 DA"}]],[[{"t":"Oran, aller-retour"}],[{"t":"6 800 DA"}]]]}]"#,
            r#"[{"k":"table","rows":[[[{"t":"الحافلة"}],[{"t":"السعر"}]],[[{"t":"الجزائر، ذهابًا وإيابًا"}],[{"t":"2,400 دج"}]],[[{"t":"وهران، ذهابًا وإيابًا"}],[{"t":"6,800 دج"}]]]}]"#,
        ));
        let runs = !matches!(
            state,
            "guest" | "guestread" | "closedguest" | "questionread" | "questionopen"
        );
        Page {
            row,
            runs,
            mine: state != "questionread",
            seen_by: if closed {
                SeenBy::Nobody
            } else {
                SeenBy::Invited
            },
            called_by: self.who(0),
            closed_by: closed.then(|| self.who(0)).flatten(),
            closed_on: closed.then(|| "2026-12-16".into()),
            begun: !coming,
            over: !coming,
            to: vec![
                For {
                    title: Some("t1".into()),
                    name: "Board member".into(),
                    builtin: Some("board_member".into()),
                    people: 9,
                    ..For::default()
                },
                For {
                    id: Some("5".into()),
                    name: self.name(5),
                    ..For::default()
                },
            ],
            people: (0..10)
                .map(|i| Invited {
                    id: i.to_string(),
                    name: self.name(i),
                    came: told && i < 8,
                })
                .collect(),
            programme: if closed { vec![] } else { programme },
            report: if told { self.report() } else { vec![] },
            report_on: told.then(|| "2026-12-14T19:20".into()),
            added: match state {
                _ if closed || told => vec![],
                "question" | "questionread" | "questionopen" => {
                    let open = state == "questionopen";
                    let answer = |i: usize, answer: serde_json::Value| Answer {
                        name: self.name(i),
                        answer,
                    };
                    vec![Added {
                        id: "a3".into(),
                        by: self.who(0),
                        mine: state == "question",
                        question: Some(self.question(open)),
                        my: (state == "question").then(|| "c1".into()),
                        answers: if open {
                            vec![
                                answer(
                                    1,
                                    self.n(
                                        "The printer’s rules",
                                        "Les règles de l’imprimante",
                                        "قواعد الطابعة",
                                    )
                                    .into(),
                                ),
                                answer(
                                    4,
                                    self.n(
                                        "The open day",
                                        "La journée portes ouvertes",
                                        "اليوم المفتوح",
                                    )
                                    .into(),
                                ),
                            ]
                        } else {
                            vec![
                                answer(1, "c1".into()),
                                answer(4, "c2".into()),
                                answer(0, "c1".into()),
                                answer(7, "c1".into()),
                            ]
                        },
                        ..Added::default()
                    }]
                }
                "files" => vec![Added {
                    id: "a2".into(),
                    by: self.who(1),
                    files: vec![TaskFile {
                        id: "f1".into(),
                        name: "bus-quote.pdf".into(),
                        mime: "application/pdf".into(),
                        size: 180_000,
                    }],
                    mine: true,
                    ..Added::default()
                }],
                _ => vec![Added {
                    id: "a1".into(),
                    by: self.who(1),
                    body: bus,
                    ..Added::default()
                }],
            },
        }
    }

    fn question(&self, open: bool) -> wameedh_supa::workshops::FormQuestion {
        let json = if open {
            r#"{"id":"a3","kind":"short","label":{"en":"What else should we talk about?","fr":"De quoi d’autre faut-il parler ?","ar":"عمّ نتحدث أيضًا؟"}}"#
        } else {
            r#"{"id":"a3","kind":"choice","label":{"en":"Which day for the next one?","fr":"Quel jour pour la prochaine ?","ar":"أي يوم للاجتماع القادم؟"},
                "settings":{"choices":[{"value":"c1","en":"Sunday 11 January","fr":"Dimanche 11 janvier","ar":"الأحد 11 جانفي"},
                {"value":"c2","en":"Tuesday 13 January","fr":"Mardi 13 janvier","ar":"الثلاثاء 13 جانفي"},
                {"value":"c3","en":"Either","fr":"Les deux me vont","ar":"كلاهما يناسبني"}]}}"#
        };
        serde_json::from_str(json).unwrap_or_default()
    }

    fn report(&self) -> Vec<Block> {
        self.blocks(&self.n(
            r#"[{"k":"ol","items":[[{"t":"Embedded Systems: 22 of 24 finished; certificates go out Thursday."}],[{"t":"Roboko: the bus to Oran is booked, 6,800 DA each; the club pays half."}],[{"t":"3D printer: one print at a time, written in the log."}]]},{"k":"p","c":[{"t":"Decided","b":true}]},{"k":"ul","items":[[{"t":"Bilal writes the printer rules by Fri 19 Dec."}],[{"t":"Yanis collects the trip money by Mon 22 Dec."}]]}]"#,
            r#"[{"k":"ol","items":[[{"t":"Embedded Systems : 22 sur 24 ont terminé ; les certificats partent jeudi."}],[{"t":"Roboko : le bus pour Oran est réservé, 6 800 DA chacun ; le club paie la moitié."}],[{"t":"Imprimante 3D : une impression à la fois, notée dans le registre."}]]},{"k":"p","c":[{"t":"Décidé","b":true}]},{"k":"ul","items":[[{"t":"Bilal écrit les règles de l’imprimante avant le ven. 19 déc."}],[{"t":"Yanis collecte l’argent du voyage avant le lun. 22 déc."}]]}]"#,
            r#"[{"k":"ol","items":[[{"t":"Embedded Systems: أنهى 22 من 24؛ تُرسل الشهادات يوم الخميس."}],[{"t":"Roboko: حُجزت الحافلة إلى وهران، 6,800 دج للشخص؛ يدفع النادي النصف."}],[{"t":"الطابعة: طباعة واحدة في كل مرة، تُكتب في السجل."}]]},{"k":"p","c":[{"t":"تقرّر","b":true}]},{"k":"ul","items":[[{"t":"يكتب بلال قواعد الطابعة قبل الجمعة 19 ديسمبر."}],[{"t":"يجمع يانيس مال الرحلة قبل الاثنين 22 ديسمبر."}]]}]"#,
        ))
    }
}

/// `#meetings-…`: P7.14.
#[component]
pub fn MeetingsPreview(#[prop(into)] state: String) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let w = Words(ui.lang.get_untracked());
    let is = |l: &[&str]| l.contains(&state.as_str());
    let pc = use_pc();
    let today = Day {
        year: 2026,
        month: 12,
        day: 16,
    };
    let look = Look::new();
    let form_state = state.strip_prefix("form").map(str::to_string);
    look.history
        .set(is(&["history", "nomatch", "read", "saved", "export"]));
    if state == "nomatch" {
        look.words.set("chess".into());
    }
    let list = is(&[
        "full",
        "history",
        "nomatch",
        "none",
        "loading",
        "error",
        "listoffline",
        "export",
    ]);
    if !list && form_state.is_none() {
        look.picked
            .set(Some(if state == "coming" { "m1" } else { "m3" }.into()));
    }
    let lists = match state.as_str() {
        "loading" => Load::Loading,
        "error" => Load::Error("D-503".into()),
        s => Load::Ready(w.lists(s)),
    };
    let one = match state.as_str() {
        "oneloading" => Load::Loading,
        "gone" => Load::Error("W-404".into()),
        "oneerror" => Load::Error("D-503".into()),
        s => Load::Ready(w.page(s)),
    };
    let desk = Desk::new();
    desk.saved.set(state == "saved");
    desk.more.set(state == "more");
    desk.cancel_open.set(state == "cancel");
    if state == "see" {
        desk.see_open.set(true);
    }
    if is(&["add", "addtext", "addfile", "addbig", "notadded"]) {
        desk.add();
        desk.adding.set(match state.as_str() {
            "add" => "",
            "addtext" | "notadded" => "text",
            _ => "files",
        });
        if desk.adding.get_untracked() == "text" {
            desk.text.set(w.report()[1..].to_vec());
        }
        if state == "addfile" {
            let sent = Sent {
                size: 180_000,
                going: Some(40),
                ..Sent::default()
            };
            desk.files.push("bus-quote.pdf", sent);
        }
        if state == "addbig" {
            desk.files
                .refused
                .set(Some(("trip.mov".into(), 240_000_000.0)));
        }
    }
    if is(&[
        "report",
        "reportsaving",
        "reportnotsaved",
        "reportempty",
        "came",
    ]) {
        desk.write(&w.page("saved"));
        if state == "reportempty" {
            desk.report.set(vec![]);
            desk.came.update(|c| c.clear());
            desk.no_words.set(true);
        }
        desk.came_open.set(state == "came");
        if state == "reportsaving" {
            desk.busy.set(Some("report"));
        }
    }
    if is(&["ask", "asknot"]) {
        desk.ask();
        if state == "asknot" {
            desk.question.start.set_value(Some("notsaved".into()));
        }
    }
    if is(&["notadded", "reportnotsaved", "notdone"]) {
        desk.failed.set(Some("D-503".into()));
    }
    let form = MeetingForm::new();
    if let Some(s) = &form_state {
        let p = w.page("coming");
        let title = |id: &str, name: &str, b: &str, n: usize| Title {
            id: id.into(),
            name: name.into(),
            builtin: Some(b.into()),
            people: (100..100 + n).map(|i| format!("{id}{i}")).collect(),
        };
        form.titles.set(vec![
            title("t1", "Board member", "board_member", 9),
            title("t2", "Head of media", "head_of_media", 1),
            title("t3", "Media team", "media_team", 14),
            title("t4", "Head of projects", "head_of_projects", 1),
        ]);
        if s != "new" && s != "empty" {
            form.edit(&p);
            if s != "edit" {
                form.id.set(String::new());
            }
        }
        form.open.set(true);
        match s.as_str() {
            "noplace" => {
                form.place.set(String::new());
                form.tried.set(true);
            }
            "empty" => form.tried.set(true),
            "notsent" => form.failed.set(Some("D-503".into())),
            "sending" => form.saving.set(true),
            "people" => form.choosing.set(true),
            "found" => {
                form.choosing.set(true);
                form.finder.words.set("Ra".into());
                form.finder.found.set(vec![FoundPerson {
                    id: "8".into(),
                    name: w.name(8),
                    username: Some("rami.ziani".into()),
                    ..Default::default()
                }]);
            }
            _ => {}
        }
    }
    let offline = is(&["listoffline", "offline", "formoffline"]);
    let at = Signal::stored(offline.then(|| "09:40".to_string()));
    let acts = Acts {
        retry: nothing(),
        add: Callback::new(move |()| form.add()),
        leave: nothing(),
    };
    let meeting_acts = MeetingActs {
        back: Callback::new(move |()| look.picked.set(None)),
        retry: nothing(),
        add: nothing(),
        take_off: nothing(),
        ask: nothing(),
        answer: nothing(),
        report: nothing(),
        shown_to: nothing(),
        edit: Callback::new(move |p: Page| form.edit(&p)),
        cancel: nothing(),
        send_file: nothing(),
        open_file: nothing(),
    };
    let st = RwSignal::new(lists);
    let on = RwSignal::new(one);
    let screen = move |phone: bool| {
        let the_form = ViewFn::from(move || {
            view! { <MeetingFormPage form=form phone=phone today=today offline=offline on_save=nothing() /> }
        });
        let the_one = ViewFn::from(move || {
            view! { <Meeting state=on desk=desk acts=meeting_acts today=today phone=phone offline=offline /> }
        });
        view! {
            <Meetings state=st look=look acts=acts today=today phone=phone offline=offline
                loaded_at=at writing=form.open reporting=desk.writing form=the_form one=the_one />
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
