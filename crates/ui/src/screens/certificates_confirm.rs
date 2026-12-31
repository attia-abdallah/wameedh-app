//! P4.02 Certificates to confirm (Figma 106:774 PC, 106:1299 phone) and P4.04 Organiser
//! certificates (114:8093, 108:3312): every certificate a workshop made, what each person
//! did there, and who gets theirs. Nobody sees a certificate before it is confirmed.

use std::collections::HashSet;

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::given::{
    Certificate, Certificates, CountedTask, NewCertificate, Standing, Status, TaskStands,
    WorkshopSession,
};

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, Checkbox, ChoiceGroup, ChoiceOption, IconButton, ListCard, ListRow, RowEnd,
    SkeletonCard, SkeletonRow, StateBlock,
};
use crate::i18n::{Sentences, t};
use crate::icons::{Icon, IconView};
use crate::pdf;
use crate::screens::application_status::moment;
use crate::screens::certificate_forms::{
    AddForm, AddSheet, WithdrawForm, WithdrawSheet, role_name, small_note,
};
use crate::screens::certificate_paper::{Pictures, on_two_lines};
use crate::screens::certificate_person::{Beside, PersonActs, facts, history_rows};
use crate::screens::check_parts::first_name;
use crate::screens::contacts::{joined, not_loaded, offline_line};
use crate::screens::shell::{Inspector, PanelClose, on_empty};
use crate::shared::export::{Chosen, Column, ExportForm, ExportRow, export_list, list_table};
use crate::shared::load::Load;
use crate::shared::names::PersonName;

pub type ConfirmState = Load<Certificates>;

#[derive(Clone, Copy)]
pub struct Acts {
    pub person: PersonActs,
    pub on_withdraw: Callback<()>,
    pub on_add: Callback<NewCertificate>,
    /// Every PDF in one ZIP.
    pub on_all: Callback<()>,
    /// One for each team that has none.
    pub on_teams: Callback<()>,
    pub on_retry: Callback<()>,
    pub on_back: Callback<()>,
}

/// What was just done, or didn't work: its words' key, how many, whose, and the error's code.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Told {
    pub key: &'static str,
    pub n: usize,
    pub name: String,
    pub code: String,
}

/// What is open, ticked and said. It outlives the page, so turning the phone loses nothing.
#[derive(Clone, Copy)]
pub struct Look {
    pub view: RwSignal<Standing>,
    /// The organisers' and the teams' own pages (P4.04).
    pub whose: RwSignal<Whose>,
    /// The teams' are being made.
    pub making: RwSignal<bool>,
    pub picked: RwSignal<Option<String>>,
    /// Those ticked or unticked by hand: the others are as they started.
    pub flipped: RwSignal<HashSet<String>>,
    /// Phone: ticks show once Select is pressed.
    pub selecting: RwSignal<bool>,
    pub busy: RwSignal<Option<Standing>>,
    pub again_busy: RwSignal<bool>,
    pub done: RwSignal<Option<Told>>,
    pub failed: RwSignal<Option<Told>>,
    /// The PDF being made; and how many of all of them are ready.
    pub saving: RwSignal<Option<String>>,
    pub zipping: RwSignal<Option<(usize, usize)>>,
    pub pictures: Pictures,
    pub add: AddForm,
    pub withdraw: WithdrawForm,
}

impl Look {
    pub fn new() -> Self {
        Self {
            view: RwSignal::new(Standing::ToConfirm),
            whose: RwSignal::new(Whose::People),
            making: RwSignal::new(false),
            picked: RwSignal::new(None),
            flipped: RwSignal::new(HashSet::new()),
            selecting: RwSignal::new(false),
            busy: RwSignal::new(None),
            again_busy: RwSignal::new(false),
            done: RwSignal::new(None),
            failed: RwSignal::new(None),
            saving: RwSignal::new(None),
            zipping: RwSignal::new(None),
            pictures: RwSignal::new(Default::default()),
            add: AddForm::new(),
            withdraw: WithdrawForm::new(),
        }
    }

    pub fn clear(&self) {
        self.view.set(Standing::ToConfirm);
        self.whose.set(Whose::People);
        self.making.set(false);
        self.picked.set(None);
        self.flipped.set(HashSet::new());
        self.selecting.set(false);
        self.busy.set(None);
        self.again_busy.set(false);
        self.saving.set(None);
        self.zipping.set(None);
        self.quiet();
        self.pictures.set(Default::default());
        self.add.clear();
        self.withdraw.clear();
    }

    /// What was said about the last thing goes.
    pub fn quiet(&self) {
        self.done.set(None);
        self.failed.set(None);
    }

    pub fn pick(&self, id: Option<String>) {
        self.quiet();
        self.picked.set(id);
    }

    fn show(&self, view: Standing, whose: Whose) {
        self.pick(None);
        self.selecting.set(false);
        self.view.set(view);
        self.whose.set(whose);
    }

    pub fn failed(&self, key: &'static str, code: String) {
        self.failed.set(Some(Told {
            key,
            code,
            ..Told::default()
        }));
    }
}

fn is_ticked(c: &Certificate, flipped: &HashSet<String>) -> bool {
    matches!(c.state, Standing::ToConfirm | Standing::Held)
        && c.ticked_first() != flipped.contains(&c.id)
}

/// Whose certificates are listed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Whose {
    People,
    Organisers,
    /// One for a whole team.
    Teams,
}

impl Whose {
    fn of(c: &Certificate) -> Self {
        if c.of_team() {
            Self::Teams
        } else if c.of_organiser() {
            Self::Organisers
        } else {
            Self::People
        }
    }
}

/// The rows of a view. Those withdrawn stay with the ones confirmed, last.
fn listed(all: &Certificates, view: Standing, whose: Whose) -> Vec<Certificate> {
    let mut rows: Vec<_> = all
        .certificates
        .iter()
        .filter(|c| Whose::of(c) == whose)
        .filter(|c| {
            whose != Whose::People
                || c.state == view
                || view == Standing::Confirmed && c.state == Standing::Withdrawn
        })
        .cloned()
        .collect();
    rows.sort_by_key(|c| c.state == Standing::Withdrawn);
    rows
}

pub fn with(lang: Lang, key: &str, parts: &[(&'static str, String)]) -> String {
    let mut a = FluentArgs::new();
    for (k, v) in parts {
        a.set(*k, v.clone());
    }
    t(lang, key, Some(&a))
}

pub fn with_n(lang: Lang, key: &str, n: usize) -> String {
    let mut a = FluentArgs::new();
    a.set("n", n);
    t(lang, key, Some(&a))
}

/// "2 of 3, 1 justified". Someone without an account has no sessions.
fn sessions_line(lang: Lang, all: &Certificates, c: &Certificate) -> String {
    if c.person.is_none() || all.sessions.is_empty() {
        return String::new();
    }
    let (came, justified, absent) = c.came();
    let came = with(
        lang,
        "cc-came",
        &[
            ("n", came.to_string()),
            ("all", all.sessions.len().to_string()),
        ],
    );
    let justified = (justified > 0).then(|| with_n(lang, "cc-n-justified", justified));
    let absent = (absent > 0).then(|| with_n(lang, "cc-n-absent", absent));
    joined(
        lang,
        &[Some(&came), justified.as_deref(), absent.as_deref()],
    )
}

/// "3 of 4"; nothing when they have no task.
fn tasks_line(lang: Lang, c: &Certificate) -> String {
    let (done, of) = c.did();
    if of == 0 {
        return String::new();
    }
    let both = [("n", done.to_string()), ("all", of.to_string())];
    with(lang, "cc-came", &both)
}

/// "Signed"; "Waiting" once they did something; else "None".
fn sign_line(lang: Lang, all: &Certificates, c: &Certificate) -> String {
    if !all.signs || c.person.is_none() {
        return String::new();
    }
    let did = c
        .tasks
        .values()
        .any(|t| matches!(t.state.as_str(), "done" | "handed"));
    let key = match c.signed {
        Some(_) => "cc-signed",
        None if did => "cc-sign-waiting",
        None => "cc-sign-none",
    };
    t(lang, key, None)
}

/// "3 of 4", or with what is counted: "3 of 4 tasks".
fn count_line(lang: Lang, key: &str, n: usize, all: usize) -> String {
    let mut a = FluentArgs::new();
    a.set("n", n);
    a.set("all", all);
    t(lang, key, Some(&a))
}

/// "Task 3"; one without a number by its title, with their team.
fn task_name(lang: Lang, x: &CountedTask, stands: &TaskStands) -> String {
    match (x.number, &stands.team) {
        (Some(n), _) => with_n(lang, "ls-task-n", n as usize),
        (None, Some(team)) => format!(
            "{}{}{team}",
            x.title,
            if lang == Lang::Ar { "، " } else { ", " }
        ),
        (None, None) => x.title.clone(),
    }
}

/// Each task and how it went, those that follow each other and went the same together
/// ("Task 1, Task 2: Done"); then who signed them off.
fn task_rows(lang: Lang, all: &Certificates, c: &Certificate) -> Vec<(String, String)> {
    let comma = if lang == Lang::Ar { "، " } else { ", " };
    let mut rows: Vec<(String, String)> = Vec::new();
    for x in &all.tasks {
        let Some(stands) = c.tasks.get(&x.id) else {
            continue;
        };
        let name = task_name(lang, x, stands);
        let said = t(
            lang,
            match stands.state.as_str() {
                "done" => "ls-done",
                "handed" => "ls-handed",
                _ => "ls-not-handed",
            },
            None,
        );
        match rows.last_mut() {
            Some(last) if last.1 == said => last.0 = format!("{}{comma}{name}", last.0),
            _ => rows.push((name, said)),
        }
    }
    rows.extend(signed_row(lang, all, c));
    rows
}

/// Who signed them off, or that nobody has yet; nothing where nobody signs.
fn signed_row(lang: Lang, all: &Certificates, c: &Certificate) -> Option<(String, String)> {
    (all.signs && c.person.is_some()).then(|| {
        let mentor = c.signed.as_ref().is_some_and(|s| s.mentor);
        let said = match &c.signed {
            Some(s) if s.mentor => t(lang, "cc-signed-mentor", None),
            Some(s) => match &s.by {
                Some(by) => with(lang, "cc-signed-by", &[("name", by.clone())]),
                None => t(lang, "cc-signed", None),
            },
            None => t(lang, "cc-not-signed", None),
        };
        (
            t(lang, if mentor { "cc-mentor" } else { "cc-sign-off" }, None),
            said,
        )
    })
}

/// On a phone (106:1363), one line each: "2 of 3. Thu 10 Dec justified: exam rescheduled",
/// "3 of 4. Task 3 not handed in", "Signed off by the mentor".
fn summed_up(lang: Lang, all: &Certificates, c: &Certificate) -> Vec<(String, String)> {
    let mut rows = Vec::new();
    let sessions = !(c.person.is_none() || all.sessions.is_empty());
    if sessions {
        let (came, _, _) = c.came();
        let mut said = vec![count_line(lang, "cc-came", came, all.sessions.len())];
        for (i, s) in all.sessions.iter().enumerate() {
            let day = session_day(lang, s, i);
            let went = c.attendance.get(&s.id).and_then(|a| Some((a, a.status?)));
            let day = ("day", day);
            said.push(match went {
                Some((_, Status::Present)) => continue,
                Some((a, Status::Justified)) => match &a.reason {
                    Some(why) => with(
                        lang,
                        "cc-day-justified-why",
                        &[day, ("reason", why.clone())],
                    ),
                    None => with(lang, "cc-day-justified", &[day]),
                },
                Some((_, Status::Absent)) => with(lang, "cc-day-absent", &[day]),
                None => with(lang, "cc-day-not-marked", &[day]),
            });
        }
        rows.push((t(lang, "cc-sessions", None), said.join(". ")));
    }
    let (done, of) = c.did();
    if of > 0 {
        let mut said = vec![count_line(lang, "cc-came", done, of)];
        for (state, key) in [("handed", "cc-tasks-handed"), ("", "cc-tasks-missing")] {
            let names: Vec<String> = all
                .tasks
                .iter()
                .filter_map(|x| Some((x, c.tasks.get(&x.id)?)))
                .filter(|(_, how)| match how.state.as_str() {
                    "done" => false,
                    "handed" => state == "handed",
                    _ => state.is_empty(),
                })
                .map(|(x, how)| task_name(lang, x, how))
                .collect();
            if !names.is_empty() {
                let names = names.join(if lang == Lang::Ar { "، " } else { ", " });
                said.push(with(lang, key, &[("tasks", names)]));
            }
        }
        rows.push((t(lang, "cc-tasks", None), said.join(". ")));
    }
    rows.extend(signed_row(lang, all, c));
    rows
}

pub fn state_name(lang: Lang, s: Standing) -> String {
    t(lang, &format!("cc-is-{}", s.key().replace('_', "-")), None)
}

/// Under a name: on a phone their sessions; for an organiser what they did, and where it is.
fn caption(lang: Lang, all: &Certificates, c: &Certificate, two: bool) -> String {
    let state = (c.state != Standing::ToConfirm).then(|| state_name(lang, c.state));
    if c.of_team() {
        let all = &c.now.members;
        let who = if all.len() > 3 {
            with_n(lang, "cc-n-members", all.len())
        } else {
            let sep = if lang == Lang::Ar { "، " } else { ", " };
            let first: Vec<_> = all.iter().map(|m| first_name(&m.name)).collect();
            first.join(sep)
        };
        return match state {
            Some(s) => with(lang, "cc-team-line", &[("state", s), ("who", who)]),
            None => who,
        };
    }
    if c.of_organiser() {
        return joined(lang, &[Some(&role_name(lang, &c.role)), state.as_deref()]);
    }
    let gone = state.filter(|_| c.state == Standing::Withdrawn);
    if c.person.is_none() {
        return gone.unwrap_or_default();
    }
    // One thing at a time (106:1299): what needs a look comes before the counts, and a name
    // on two lines says so with its own mark.
    if two && gone.is_none() {
        return String::new();
    }
    let (done, of) = c.did();
    if all.signs && c.signed.is_none() && done > 0 && gone.is_none() {
        return t(lang, "cc-no-sign-off", None);
    }
    let (came, justified, _) = c.came();
    let n = all.sessions.len();
    let sessions = (n > 0).then(|| count_line(lang, "cc-line-sessions", came, n));
    let justified = (justified > 0).then(|| with_n(lang, "cc-n-justified", justified));
    let tasks =
        (of > 0 && justified.is_none()).then(|| count_line(lang, "cc-line-tasks", done, of));
    joined(
        lang,
        &[
            sessions.as_deref(),
            justified.as_deref(),
            tasks.as_deref(),
            gone.as_deref(),
        ],
    )
}

fn session_day(lang: Lang, s: &WorkshopSession, i: usize) -> String {
    match &s.day {
        Some(d) => moment(lang, d),
        None => s
            .title
            .clone()
            .unwrap_or_else(|| with_n(lang, "dr-session", i + 1)),
    }
}

/// Each session's day, and how it went.
fn session_rows(lang: Lang, all: &Certificates, c: &Certificate) -> Vec<(String, String)> {
    if c.person.is_none() {
        return Vec::new();
    }
    all.sessions
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let day = session_day(lang, s, i);
            let went = c.attendance.get(&s.id).and_then(|a| Some((a, a.status?)));
            let said = match went {
                Some((a, Status::Present)) => joined(
                    lang,
                    &[Some(&t(lang, "dr-present", None)), a.time.as_deref()],
                ),
                Some((a, Status::Justified)) => match &a.reason {
                    Some(r) => with(lang, "cc-justified-why", &[("reason", r.clone())]),
                    None => t(lang, "dr-justified", None),
                },
                Some((_, Status::Absent)) => t(lang, "dr-absent", None),
                None => t(lang, "cc-not-marked", None),
            };
            (day, said)
        })
        .collect()
}

pub const PARTS: [&str; 8] = [
    "cc-student-id",
    "cc-state",
    "cc-sessions",
    "cc-tasks",
    "cc-sign-off",
    "cc-as",
    "cc-code",
    "cc-email",
];

fn table(c: &Chosen, all: &Certificates, rows: &[&Certificate]) -> pdf::Table {
    use pdf::Look::{Code, Name, Plain};
    let lang = c.lang;
    let columns: [Column<Certificate>; 9] = [
        ("cc-name", 170.0, Name, &|c| c.now.name.clone()),
        ("cc-student-id", 95.0, Plain, &|c| {
            c.student_id.clone().unwrap_or_default()
        }),
        ("cc-state", 80.0, Plain, &|c| state_name(lang, c.state)),
        ("cc-sessions", 110.0, Plain, &|c| {
            sessions_line(lang, all, c)
        }),
        ("cc-tasks", 55.0, Plain, &|c| tasks_line(lang, c)),
        ("cc-sign-off", 60.0, Plain, &|c| sign_line(lang, all, c)),
        ("cc-as", 90.0, Plain, &|c| role_name(lang, &c.role)),
        ("cc-code", 90.0, Code, &|c| c.code.clone()),
        ("cc-email", 130.0, Plain, &|c| {
            c.email.clone().unwrap_or_default()
        }),
    ];
    list_table(
        c,
        "cc-export-title",
        all.name.clone(),
        "cc-name",
        rows,
        &columns,
    )
}

#[component]
pub fn CertificatesConfirm(
    state: Signal<ConfirmState>,
    look: Look,
    acts: Acts,
    offline: Signal<bool>,
    loaded_at: Signal<Option<String>>,
    phone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |key: &'static str| Signal::derive(move || t(ui.lang.get(), key, None));
    let ready = move || {
        state.with(|s| match s {
            Load::Ready(a) => Some(a.clone()),
            _ => None,
        })
    };
    let everything = Signal::derive(move || ready().unwrap_or_default());
    let may_edit = Memo::new(move |_| state.with(|s| matches!(s, Load::Ready(a) if a.may_edit)));
    let may_create =
        Memo::new(move |_| state.with(|s| matches!(s, Load::Ready(a) if a.may_create)));
    let may_confirm =
        Memo::new(move |_| state.with(|s| matches!(s, Load::Ready(a) if a.may_confirm)));
    let any = Memo::new(move |_| {
        state.with(|s| matches!(s, Load::Ready(a) if !a.certificates.is_empty()))
    });
    let rows = Memo::new(move |_| {
        ready().map_or_else(Vec::new, |a| listed(&a, look.view.get(), look.whose.get()))
    });
    let people = Memo::new(move |_| look.whose.get() == Whose::People);
    let ticked = Memo::new(move |_| {
        look.flipped.with(|f| {
            rows.with(|r| {
                r.iter()
                    .filter(|c| is_ticked(c, f))
                    .map(|c| c.id.clone())
                    .collect::<Vec<_>>()
            })
        })
    });
    let open_one = Memo::new(move |_| {
        let id = look.picked.get()?;
        ready()?.certificates.into_iter().find(|c| c.id == id)
    });
    // On PC the first person shows beside the list from the start (106:774).
    let beside = Memo::new(move |_| open_one.get().or_else(|| rows.with(|r| r.first().cloned())));
    let export = ExportForm::new("certificates", &PARTS);

    let person = Beside {
        ui,
        look,
        acts: acts.person,
        offline,
    };
    let said = move || person.said();
    let withdraws =
        Memo::new(move |_| state.with(|s| matches!(s, Load::Ready(a) if a.may_withdraw)));
    let offline_note = move || {
        (offline.get() && any.get()).then(|| {
            view! {
                {offline_line(ui.lang.get(), loaded_at.get())}
                <p class="apl-sub t-body">{tr("cc-offline")}</p>
            }
        })
    };
    let sub = move || {
        let lang = ui.lang.get();
        ready().map(|a| {
            let n = a
                .certificates
                .iter()
                .filter(|c| c.state != Standing::Withdrawn)
                .count();
            let made = a.made.as_ref().map(|d| {
                let mut f = FluentArgs::new();
                f.set("n", n);
                f.set("day", moment(lang, d));
                t(lang, "cc-made", Some(&f))
            });
            let line: Vec<String> = [Some(format!("\u{2068}{}\u{2069}", a.name)), made]
                .into_iter()
                .flatten()
                .collect();
            view! { <p class="apl-sub t-body">{line.sentences()}</p> }
        })
    };

    let add_button = move |kind: ButtonKind| {
        may_create.get().then(|| {
            view! {
                <Button label=tr("apl-add") kind=kind disabled=offline
                    on_click=Callback::new(move |()| { look.quiet(); look.add.show(); }) />
            }
        })
    };
    let all_label = Signal::derive(move || {
        let lang = ui.lang.get();
        match look.zipping.get() {
            Some((n, all)) => with(
                lang,
                "cc-making-pdfs",
                &[("n", n.to_string()), ("all", all.to_string())],
            ),
            None => t(lang, "cc-all-pdfs", None),
        }
    });
    let all_buttons = move || {
        any.get().then(|| view! {
            <Button label=all_label kind=ButtonKind::Quiet
                disabled=Signal::derive(move || offline.get() || look.zipping.with(Option::is_some)) on_click=acts.on_all />
            <Button label=tr("cc-export") kind=ButtonKind::Quiet on_click=Callback::new(move |()| export.start(String::new())) />
        })
    };
    let views = move || {
        any.get().then(|| {
            let lang = ui.lang.get();
            let all = ready().unwrap_or_default();
            let one = |s: Standing| {
                view! {
                    <button type="button" class="view t-label" aria-pressed=move || (look.view.get() == s).to_string()
                        on:click=move |_| look.show(s, Whose::People)>
                        {with_n(lang, &format!("cc-view-{}", s.key().replace('_', "-")), all.of(false, s))}
                    </button>
                }
            };
            view! {
                <div class="views">
                    {one(Standing::ToConfirm)}
                    {one(Standing::Held)}
                    {one(Standing::Confirmed)}
                    {(!phone).then(|| view! {
                        <button type="button" class="view t-label" on:click=move |_| look.show(Standing::ToConfirm, Whose::Organisers)>
                            {with_n(lang, "cc-view-organisers", all.organisers())}
                        </button>
                    })}
                </div>
            }
        })
    };
    // Each person, or one per team: where the workshop has teams.
    let has_teams = Memo::new(move |_| {
        everything.with(|a| a.teams > 0 || a.certificates.iter().any(Certificate::of_team))
    });
    let kinds = Signal::derive(move || {
        [("people", "cc-each-person"), ("teams", "cc-one-per-team")]
            .map(|(v, k)| ChoiceOption {
                value: v.into(),
                label: t(ui.lang.get(), k, None),
            })
            .to_vec()
    });
    let kind = RwSignal::new(String::new());
    Effect::new(move |_| {
        let now = if look.whose.get() == Whose::Teams {
            "teams"
        } else {
            "people"
        };
        if kind.with_untracked(|k| k != now) {
            kind.set(now.into());
        }
    });
    Effect::new(move |_| {
        let now = kind.get();
        let was = look.whose.get_untracked();
        if now == "teams" && was != Whose::Teams {
            look.show(Standing::ToConfirm, Whose::Teams);
        } else if now == "people" && was == Whose::Teams {
            look.show(Standing::ToConfirm, Whose::People);
        }
    });
    let kind_choice = move || {
        (has_teams.get() && look.whose.get() != Whose::Organisers).then(|| {
            view! { <div class="cd-no-label cc-kinds"><ChoiceGroup label=tr("ca-whose") options=kinds value=kind /></div> }
        })
    };
    let make_teams = move || {
        let n = everything.with(|a| a.teams);
        (look.whose.get() == Whose::Teams && n > 0 && may_create.get()).then(|| {
            view! {
                <Button label=with_n(ui.lang.get(), "cc-make-teams", n) kind=ButtonKind::Secondary
                    disabled=offline busy=look.making on_click=acts.on_teams />
            }
        })
    };
    // A phone hasn't the room for the fourth word: it is a row of its own.
    let organisers_row = move || {
        any.get().then(|| {
            let n = everything.with(Certificates::organisers);
            view! {
                <ListCard>
                    <ListRow title=tr("cc-organisers") caption=with_n(ui.lang.get(), "cc-n-certificates", n)
                        end=RowEnd::Chevron on_click=Callback::new(move |()| look.show(Standing::ToConfirm, Whose::Organisers)) />
                </ListCard>
            }
        })
    };

    // Ticks are for those still to decide, by whoever may.
    let ticks = Memo::new(move |_| {
        may_confirm.get()
            && (!phone || look.selecting.get())
            && rows.with(|r| {
                r.iter()
                    .any(|c| matches!(c.state, Standing::ToConfirm | Standing::Held))
            })
    });
    let tick = move |c: &Certificate| {
        if !ticks.get_untracked() {
            return None;
        }
        if matches!(c.state, Standing::Confirmed | Standing::Withdrawn) {
            return Some(view! { <span class="cc-no-tick"></span> }.into_any());
        }
        let on = RwSignal::new(look.flipped.with_untracked(|f| is_ticked(c, f)));
        let c = StoredValue::new(c.clone());
        // Ticked by hand here, or by the box that ticks them all.
        Effect::new(move |_| {
            let on = on.get();
            let now = look
                .flipped
                .with_untracked(|f| c.with_value(|c| is_ticked(c, f)));
            if on != now {
                look.flipped.update(|f| {
                    let id = c.with_value(|c| c.id.clone());
                    if !f.remove(&id) {
                        f.insert(id);
                    }
                });
            }
        });
        Effect::new(move |_| {
            let now = look.flipped.with(|f| c.with_value(|c| is_ticked(c, f)));
            if on.get_untracked() != now {
                on.set(now);
            }
        });
        let name = c.with_value(|c| c.now.name.clone());
        Some(
            view! { <Checkbox checked=on label=Signal::stored(name) disabled=offline /> }
                .into_any(),
        )
    };
    let tick_all = move || {
        let undecided = move || {
            rows.with_untracked(|r| {
                r.iter()
                    .filter(|c| matches!(c.state, Standing::ToConfirm | Standing::Held))
                    .cloned()
                    .collect::<Vec<_>>()
            })
        };
        let full = move |n: usize| n > 0 && n == undecided().len();
        let on = RwSignal::new(full(ticked.with_untracked(Vec::len)));
        Effect::new(move |_| {
            let now = full(ticked.with(Vec::len));
            if on.get_untracked() != now {
                on.set(now);
            }
        });
        Effect::new(move |_| {
            let want = on.get();
            if want != full(ticked.with_untracked(Vec::len)) {
                look.flipped.update(|f| {
                    for c in undecided() {
                        if is_ticked(&c, f) != want && !f.remove(&c.id) {
                            f.insert(c.id);
                        }
                    }
                });
            }
        });
        view! { <Checkbox checked=on label=tr("cc-tick-all") disabled=offline /> }
    };
    let selected =
        move |id: &str| !phone && beside.with(|b| b.as_ref().is_some_and(|b| b.id == id));
    let row = move |c: Certificate| {
        let lang = ui.lang.get_untracked();
        let all = everything.get_untracked();
        let id = StoredValue::new(c.id.clone());
        let on = Memo::new(move |_| id.with_value(|id| selected(id)));
        let two = on_two_lines(&c.now);
        let line = if phone || !people.get_untracked() {
            caption(lang, &all, &c, two)
        } else {
            String::new()
        };
        let sessions = if c.state == Standing::Withdrawn {
            state_name(lang, c.state)
        } else {
            sessions_line(lang, &all, &c)
        };
        let table = !phone && people.get_untracked();
        let withdrawn = c.state == Standing::Withdrawn;
        let tasks = (table && !all.tasks.is_empty()).then(|| {
            if withdrawn {
                String::new()
            } else {
                tasks_line(lang, &c)
            }
        });
        let sign = (table && all.signs).then(|| {
            if withdrawn {
                String::new()
            } else {
                sign_line(lang, &all, &c)
            }
        });
        view! {
            <div class="row apl-row cc-row" class:row-selected=on>
                {tick(&c)}
                <button type="button" class="apl-open" aria-current=move || on.get().then_some("true")
                    on:click=move |_| look.pick(Some(id.get_value()))>
                    <span class="row-text">
                        <span class="row-title t-body" class:t-body-strong=!phone dir="auto">{c.now.name.clone()}</span>
                        {(!line.is_empty()).then(|| view! { <span class="row-caption t-label-regular">{line}</span> })}
                        {two.then(|| small_note(t(lang, "cc-two-lines", None)))}
                    </span>
                    {table.then(|| view! { <span class="cc-col t-body">{sessions}</span> })}
                    {tasks.map(|x| view! { <span class="cc-col cc-col-tasks t-body">{x}</span> })}
                    {sign.map(|x| view! { <span class="cc-col cc-col-sign t-body">{x}</span> })}
                    {phone.then(|| view! { <IconView icon=Icon::Chevron size=20 /> })}
                </button>
            </div>
        }
    };
    let nothing = move || {
        let lang = ui.lang.get();
        let all = ready().unwrap_or_default();
        if look.whose.get() == Whose::Teams {
            return view! {
                <StateBlock icon=Icon::People title=t(lang, "cc-no-teams", None) body=t(lang, "cc-no-teams-body", None) />
            }
            .into_any();
        }
        if look.whose.get() == Whose::Organisers {
            return view! {
                <StateBlock icon=Icon::People title=t(lang, "cc-no-organisers", None) body=t(lang, "cc-no-organisers-body", None) />
            }
            .into_any();
        }
        if !all.certificates.is_empty() {
            return view! { <p class="apl-none t-body">{tr("cc-none-here")}</p> }.into_any();
        }
        let body = match &all.ends {
            Some(d) => with(lang, "cc-none-until", &[("day", moment(lang, d))]),
            None => t(lang, "cc-none-no-session", None),
        };
        view! { <StateBlock icon=Icon::Certificate title=t(lang, "cc-none", None) body=body /> }
            .into_any()
    };
    let list = move || match state.get() {
        Load::Loading => view! {
            <ListCard>{(0..5).map(|_| view! { <SkeletonRow /> }).collect_view()}</ListCard>
        }
        .into_any(),
        Load::Error(code) => not_loaded(ui.lang.get(), "cc-error", code, acts.on_retry),
        Load::Ready(_) => {
            ui.lang.track();
            let _ = ticks.get();
            let rows = rows.get();
            if rows.is_empty() {
                return nothing();
            }
            let head = (!phone && people.get_untracked()).then(|| {
                view! {
                    <div class="cc-head t-label">
                        {ticks.get_untracked().then(tick_all)}
                        <span class="cc-head-name">{tr("cc-name")}</span>
                        <span class="cc-col">{tr("cc-sessions")}</span>
                        {everything.with_untracked(|a| !a.tasks.is_empty()).then(|| view! { <span class="cc-col cc-col-tasks">{tr("cc-tasks")}</span> })}
                        {everything.with_untracked(|a| a.signs).then(|| view! { <span class="cc-col cc-col-sign">{tr("cc-sign-off")}</span> })}
                    </div>
                }
            });
            view! { <ListCard>{head}{rows.into_iter().map(row).collect_view()}</ListCard> }
                .into_any()
        }
    };

    let busy = move |to: Standing| Signal::derive(move || look.busy.get() == Some(to));
    let off = Signal::derive(move || {
        offline.get() || look.busy.with(Option::is_some) || ticked.with(Vec::is_empty)
    });
    let decide_ticked = move |to: Standing| {
        Callback::new(move |()| acts.person.on_decide.run((ticked.get_untracked(), to)))
    };
    let several = move || {
        let lang = ui.lang.get();
        let n = ticked.with(Vec::len);
        let label = with_n(lang, "cc-confirm-n", n);
        // Those held already aren't held again.
        let holds = look.view.get() != Standing::Held || !people.get();
        view! {
            {holds.then(|| view! {
                <Button label=tr("cc-hold") kind=ButtonKind::Quiet disabled=off busy=busy(Standing::Held)
                    on_click=decide_ticked(Standing::Held) />
            })}
            <Button label=label disabled=off busy=busy(Standing::Confirmed) on_click=decide_ticked(Standing::Confirmed) />
        }
    };
    let bar = move || {
        ticks.get().then(|| view! {
            <div class="cc-bar">
                <span class="t-body-strong">{move || with_n(ui.lang.get(), "apl-selected", ticked.with(Vec::len))}</span>
                <span class="cc-bar-end">{several}</span>
            </div>
        })
    };

    let about = move |c: &Certificate| {
        let lang = ui.lang.get();
        let all = everything.get();
        let sessions = session_rows(lang, &all, c);
        let tasks = task_rows(lang, &all, c);
        let tasks_title = if c.tasks.is_empty() {
            "cc-sign-off"
        } else {
            "cc-tasks"
        };
        if phone {
            let rows = summed_up(lang, &all, c);
            return view! {
                {(!c.of_organiser() && !rows.is_empty()).then(|| view! {
                    <dl class="apl-answers list-card">
                        {rows.into_iter().map(|(what, said)| view! {
                            <div class="apl-answer">
                                <dt class="t-label-regular">{what}</dt>
                                <dd class="t-body" dir="auto">{said}</dd>
                            </div>
                        }).collect_view()}
                    </dl>
                })}
                <h3 class="t-body-strong">{tr("cc-history")}</h3>
                {facts(history_rows(lang, c))}
            }
            .into_any();
        }
        view! {
            {(!c.of_organiser() && !sessions.is_empty()).then(|| view! {
                <h3 class="t-body-strong">{tr("cc-sessions")}</h3>
                {facts(sessions)}
            })}
            {(!c.of_organiser() && !tasks.is_empty()).then(|| view! {
                <h3 class="t-body-strong">{tr(tasks_title)}</h3>
                {facts(tasks)}
            })}
            <h3 class="t-body-strong">{tr("cc-history")}</h3>
            {facts(history_rows(lang, c))}
        }
        .into_any()
    };
    let sheets = move || {
        view! {
            <AddSheet form=look.add all=everything on_add=acts.on_add />
            <WithdrawSheet form=look.withdraw on_withdraw=acts.on_withdraw />
            {
                let all = Signal::derive(move || everything.with(|a| a.certificates.clone()));
                export_list(export, all, "cc-n-certificates",
                    move |lang, c: &Certificate| ExportRow {
                        id: c.id.clone(),
                        title: c.now.name.clone(),
                        line: joined(lang, &[Some(&state_name(lang, c.state)), Some(&role_name(lang, &c.role))]),
                    },
                    move |c, rows| table(c, &everything.get_untracked(), rows))
            }
        }
    };
    let title = move || {
        t(
            ui.lang.get(),
            if look.whose.get() == Whose::Organisers {
                "cc-organisers-title"
            } else {
                "cc-title"
            },
            None,
        )
    };
    let back = Callback::new(move |_| {
        if !people.get_untracked() {
            look.show(Standing::ToConfirm, Whose::People);
        } else {
            acts.on_back.run(());
        }
    });

    if phone {
        return view! {
            <div class="ct apl ct-phone cc">
                {move || {
                    if let Some(c) = open_one.get() {
                        let bar = c.clone();
                        return view! {
                            <div class="auth-nav give-nav ct-nav">
                                <IconButton icon=Icon::Back label=tr("go-back") on_click=Callback::new(move |_| look.pick(None)) />
                            </div>
                            <div class="ct-page">
                                <h1 class="t-large-title" dir="auto"><PersonName id=c.person.clone() name=c.now.name.clone() /></h1>
                                {offline_note}
                                {said}
                                {person.what(&c)}
                                {person.paper(&c)}
                                {person.members(&c)}
                                {person.given(&c, may_confirm.get(), withdraws.get())}
                                {about(&c)}
                                {person.change_rows(&c, may_edit.get())}
                                <div class="apl-actions">{person.pdf_button(&c)}</div>
                                {move || person.decisions(&bar, may_confirm.get()).map(|b| view! { <div class="ct-form-bar apl-bar">{b}</div> })}
                            </div>
                        }
                        .into_any();
                    }
                    let selecting = look.selecting.get();
                    view! {
                        <div class="auth-nav give-nav ct-nav">
                            <IconButton icon=Icon::Back label=tr("go-back")
                                on_click=Callback::new(move |_| if selecting { look.selecting.set(false) } else { back.run(()) }) />
                            <span class="ct-nav-end">{move || (!selecting).then(|| add_button(ButtonKind::Quiet))}</span>
                        </div>
                        <div class="ct-page">
                            <h1 class="t-large-title">{title}</h1>
                            {sub}
                            {offline_note}
                            {said}
                            {kind_choice}
                            {move || make_teams().map(|b| view! { <div class="apl-actions">{b}</div> })}
                            {(people.get()).then_some(views)}
                            {list}
                            {(people.get()).then_some(organisers_row)}
                            {(!selecting).then(|| view! { <div class="apl-actions">{all_buttons}</div> })}
                            {move || (may_confirm.get() && rows.with(|r| r.iter().any(|c| matches!(c.state, Standing::ToConfirm | Standing::Held)))).then(|| view! {
                                <div class="ct-form-bar apl-bar">
                                    {if look.selecting.get() {
                                        several().into_any()
                                    } else {
                                        let label = Signal::derive(move || with_n(ui.lang.get(), "cc-confirm-n", ticked.with(Vec::len)));
                                        view! {
                                            <Button label=tr("cc-select") kind=ButtonKind::Secondary disabled=offline
                                                on_click=Callback::new(move |()| { look.quiet(); look.selecting.set(true); }) />
                                            <Button label=label disabled=off busy=busy(Standing::Confirmed) on_click=decide_ticked(Standing::Confirmed) />
                                        }.into_any()
                                    }}
                                </div>
                            })}
                        </div>
                    }
                    .into_any()
                }}
                {sheets()}
            </div>
        }
        .into_any();
    }

    let pane = move || {
        if matches!(state.get(), Load::Loading) {
            return Some(
                view! { <Inspector><div class="ct-pane"><SkeletonCard /></div></Inspector> }
                    .into_any(),
            );
        }
        let c = beside.get()?;
        let wide = look.whose.get() == Whose::Organisers;
        Some(
            view! {
                <Inspector>
                    {look.picked.with(Option::is_some).then(|| view! {
                        <PanelClose on_close=Callback::new(move |()| look.pick(None)) />
                    })}
                    <div class="ct-pane cc-pane" class:cc-pane-wide=wide>
                        <h2 class="t-title" dir="auto"><PersonName id=c.person.clone() name=c.now.name.clone() /></h2>
                        {person.what(&c)}
                        {person.paper(&c)}
                        {person.members(&c)}
                        {person.given(&c, may_confirm.get(), withdraws.get())}
                        <div class="apl-actions cc-first">{person.change_buttons(&c, may_edit.get())}{person.check_button(&c)}{person.pdf_button(&c)}</div>
                        {about(&c)}
                        <div class="apl-actions">{person.decisions(&c, may_confirm.get())}</div>
                    </div>
                </Inspector>
            }
            .into_any(),
        )
    };
    view! {
        <div class="ct apl cc pc-main" on:click=move |ev| if on_empty(&ev) { look.pick(None) }>
            <section class="list-pane ct-list cc-list">
                <div class="apl-top">
                    <IconButton icon=Icon::Back label=tr("go-back") on_click=back />
                    <h1 class="t-large-title">{title}</h1>
                </div>
                {sub}
                {offline_note}
                {said}
                {move || state.with(|s| matches!(s, Load::Ready(_))).then(|| view! {
                    <div class="apl-actions">
                        {add_button(ButtonKind::Secondary)}
                        {make_teams}
                        {(look.whose.get() != Whose::Organisers).then_some(all_buttons)}
                    </div>
                })}
                {kind_choice}
                {move || (people.get()).then_some(views)}
                {list}
                {bar}
            </section>
            {pane}
        </div>
        {sheets()}
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::*;
    use wameedh_supa::given::Attended;

    fn all() -> Certificates {
        let at = |s: Status, why: Option<&str>| Attended {
            status: Some(s),
            reason: why.map(Into::into),
            time: Some("13:58".into()),
        };
        Certificates {
            sessions: ["a", "b", "c"]
                .map(|id| WorkshopSession {
                    id: id.into(),
                    day: Some("2026-12-08".into()),
                    ..Default::default()
                })
                .to_vec(),
            certificates: vec![Certificate {
                id: "1".into(),
                person: Some("p".into()),
                auto: true,
                attendance: [
                    ("a".to_string(), at(Status::Present, None)),
                    ("b".to_string(), at(Status::Justified, Some("exam"))),
                ]
                .into(),
                ..Default::default()
            }],
            ..Default::default()
        }
    }

    #[test]
    fn what_they_came_to() {
        let a = all();
        let c = &a.certificates[0];
        assert_eq!(
            sessions_line(Lang::En, &a, c).replace(['\u{2068}', '\u{2069}'], ""),
            "1 of 3, 1 justified"
        );
        let rows: Vec<String> = session_rows(Lang::En, &a, c)
            .into_iter()
            .map(|r| r.1.replace(['\u{2068}', '\u{2069}'], ""))
            .collect();
        assert_eq!(rows, ["Present, 13:58", "Justified: exam", "Not marked"]);
    }

    #[test]
    fn what_they_handed_in() {
        use wameedh_supa::given::SignedOff;
        let mut a = all();
        let c = &a.certificates[0];
        assert!(tasks_line(Lang::En, c).is_empty() && sign_line(Lang::En, &a, c).is_empty());
        assert!(task_rows(Lang::En, &a, c).is_empty());
        a.signs = true;
        a.tasks = [Some(1), Some(2), Some(3), None]
            .iter()
            .enumerate()
            .map(|(i, n)| CountedTask {
                id: i.to_string(),
                title: "Final project".into(),
                number: *n,
            })
            .collect();
        a.certificates[0].tasks = ["done", "done", "overdue", "done"]
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let team = (i == 3).then(|| "Team 4".to_string());
                let state = s.to_string();
                (i.to_string(), TaskStands { state, team })
            })
            .collect();
        let plain = |s: String| s.replace(['\u{2068}', '\u{2069}'], "");
        let c = &a.certificates[0];
        assert_eq!(plain(tasks_line(Lang::En, c)), "3 of 4");
        assert_eq!(sign_line(Lang::En, &a, c), "Waiting");
        assert_eq!(caption(Lang::En, &a, c, false), "No mentor sign-off yet");
        a.certificates[0].signed = Some(SignedOff {
            by: Some("Nour Hamidi".into()),
            mentor: true,
        });
        let c = &a.certificates[0];
        // On a phone (106:1299, 106:1363).
        assert_eq!(
            plain(caption(Lang::En, &a, c, false)),
            "1 of 3 sessions, 1 justified"
        );
        let short: Vec<String> = summed_up(Lang::En, &a, c)
            .into_iter()
            .map(|r| plain(r.1))
            .collect();
        assert!(short[0].contains(" justified: exam. "), "{}", short[0]);
        assert_eq!(
            short[1..],
            ["3 of 4. Task 3 not handed in", "Signed off by the mentor"]
        );
        let rows: Vec<String> = task_rows(Lang::En, &a, c)
            .into_iter()
            .map(|(x, y)| plain(format!("{x}: {y}")))
            .collect();
        assert_eq!(
            rows,
            [
                "Task 1, Task 2: Done",
                "Task 3: Not handed in",
                "Final project, Team 4: Done",
                "Mentor: Signed off by the mentor"
            ]
        );
    }

    #[test]
    fn a_tick_is_how_it_started_until_it_is_pressed() {
        let c = &all().certificates[0];
        assert!(is_ticked(c, &HashSet::new()));
        assert!(!is_ticked(c, &HashSet::from(["1".to_string()])));
        let held = Certificate {
            state: Standing::Held,
            ..c.clone()
        };
        assert!(!is_ticked(&held, &HashSet::new()));
    }
}
