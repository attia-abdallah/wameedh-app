//! P4.02 Certificates to confirm (Figma 106:774 PC, 106:1299 phone) and P4.04 Organiser
//! certificates (114:8093, 108:3312): every certificate a workshop made, what each person
//! did there, and who gets theirs. Nobody sees a certificate before it is confirmed.

use std::collections::HashSet;

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::given::{Certificate, Certificates, NewCertificate, Standing, Status};

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, Checkbox, IconButton, ListCard, ListRow, RowEnd, SkeletonCard, SkeletonRow,
    StateBlock,
};
use crate::i18n::{Sentences, t};
use crate::icons::{Icon, IconView};
use crate::pdf;
use crate::screens::application_status::moment;
use crate::screens::applications::message;
use crate::screens::certificate_forms::{
    AddForm, AddSheet, WithdrawForm, WithdrawSheet, role_name, small_note,
};
use crate::screens::certificate_paper::{CertificatePaper, Pictures, on_two_lines};
use crate::screens::contacts::{joined, not_loaded, offline_line};
use crate::screens::shell::{Inspector, PanelClose, on_empty};
use crate::shared::export::{Chosen, Column, ExportForm, ExportRow, export_list, list_table};
use crate::shared::load::Load;

pub type ConfirmState = Load<Certificates>;

#[derive(Clone, Copy)]
pub struct Acts {
    pub on_decide: Callback<(Vec<String>, Standing)>,
    pub on_again: Callback<String>,
    pub on_withdraw: Callback<()>,
    pub on_add: Callback<NewCertificate>,
    /// Saves one's PDF; every PDF in one ZIP.
    pub on_pdf: Callback<String>,
    pub on_all: Callback<()>,
    pub on_picture: Callback<(String, String)>,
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
    /// The organisers' own page (P4.04).
    pub organisers: RwSignal<bool>,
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
            organisers: RwSignal::new(false),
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
        self.organisers.set(false);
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

    fn pick(&self, id: Option<String>) {
        self.quiet();
        self.picked.set(id);
    }

    fn show(&self, view: Standing, organisers: bool) {
        self.pick(None);
        self.selecting.set(false);
        self.view.set(view);
        self.organisers.set(organisers);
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

/// The rows of a view. Those withdrawn stay with the ones confirmed, last.
fn listed(all: &Certificates, view: Standing, organisers: bool) -> Vec<Certificate> {
    let mut rows: Vec<_> = all
        .certificates
        .iter()
        .filter(|c| c.of_organiser() == organisers)
        .filter(|c| {
            organisers
                || c.state == view
                || view == Standing::Confirmed && c.state == Standing::Withdrawn
        })
        .cloned()
        .collect();
    rows.sort_by_key(|c| c.state == Standing::Withdrawn);
    rows
}

fn with(lang: Lang, key: &str, parts: &[(&'static str, String)]) -> String {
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

fn state_name(lang: Lang, s: Standing) -> String {
    t(lang, &format!("cc-is-{}", s.key().replace('_', "-")), None)
}

/// Under a name: on a phone their sessions; for an organiser what they did, and where it is.
fn caption(lang: Lang, all: &Certificates, c: &Certificate) -> String {
    let state = (c.state != Standing::ToConfirm).then(|| state_name(lang, c.state));
    if c.of_organiser() {
        return joined(lang, &[Some(&role_name(lang, &c.role)), state.as_deref()]);
    }
    let sessions = sessions_line(lang, all, c);
    let sessions = (!sessions.is_empty()).then(|| with(lang, "cc-sessions-of", &[("n", sessions)]));
    let gone = state.filter(|_| c.state == Standing::Withdrawn);
    joined(lang, &[sessions.as_deref(), gone.as_deref()])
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
            let day = match &s.day {
                Some(d) => moment(lang, d),
                None => s
                    .title
                    .clone()
                    .unwrap_or_else(|| with_n(lang, "dr-session", i + 1)),
            };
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

/// Who made it, whether its name is the profile's, and what was decided.
fn history_rows(lang: Lang, c: &Certificate) -> Vec<(String, String)> {
    let by = |key: &str, who: &Option<String>| match who {
        Some(name) => with(lang, &format!("{key}-by"), &[("name", name.clone())]),
        None => t(lang, key, None),
    };
    let made = if c.auto {
        t(lang, "cc-made-auto", None)
    } else {
        by("cc-added", &c.made_by)
    };
    let mut rows = vec![(made, moment(lang, &c.made))];
    if let Some(name) = &c.profile_name {
        let same = name.trim() == c.now.name.trim();
        let said = if same {
            t(lang, "cc-name-matches", None)
        } else {
            with(lang, "cc-name-differs", &[("name", name.clone())])
        };
        rows.push((t(lang, "cc-name-checked", None), said));
    }
    if let Some(at) = &c.decided {
        let key = match c.state {
            Standing::Confirmed => "cc-confirmed",
            Standing::Held => "cc-held",
            Standing::Withdrawn => "cc-withdrawn",
            Standing::ToConfirm => "cc-put-back",
        };
        rows.push((by(key, &c.decided_by), moment(lang, at)));
    }
    if let Some(reason) = &c.reason {
        rows.push((t(lang, "cc-reason", None), reason.clone()));
    }
    rows
}

pub const PARTS: [&str; 6] = [
    "cc-student-id",
    "cc-state",
    "cc-sessions",
    "cc-as",
    "cc-code",
    "cc-email",
];

fn table(c: &Chosen, all: &Certificates, rows: &[&Certificate]) -> pdf::Table {
    use pdf::Look::{Code, Name, Plain};
    let lang = c.lang;
    let columns: [Column<Certificate>; 7] = [
        ("cc-name", 170.0, Name, &|c| c.now.name.clone()),
        ("cc-student-id", 95.0, Plain, &|c| {
            c.student_id.clone().unwrap_or_default()
        }),
        ("cc-state", 80.0, Plain, &|c| state_name(lang, c.state)),
        ("cc-sessions", 110.0, Plain, &|c| {
            sessions_line(lang, all, c)
        }),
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

/// Rows of what and how, on one card.
pub fn facts(rows: Vec<(String, String)>) -> impl IntoView {
    view! {
        <dl class="cc-facts list-card">
            {rows.into_iter().map(|(what, how)| view! {
                <div class="cc-fact t-body">
                    <dt dir="auto">{what}</dt>
                    <dd dir="auto">{how}</dd>
                </div>
            }).collect_view()}
        </dl>
    }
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
    let any = Memo::new(move |_| {
        state.with(|s| matches!(s, Load::Ready(a) if !a.certificates.is_empty()))
    });
    let rows = Memo::new(move |_| {
        ready().map_or_else(Vec::new, |a| {
            listed(&a, look.view.get(), look.organisers.get())
        })
    });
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

    let said = move || {
        let lang = ui.lang.get();
        let words = |t: &Told| {
            let mut a = FluentArgs::new();
            a.set("n", t.n);
            a.set("name", t.name.clone());
            a.set("code", t.code.clone());
            crate::i18n::t(lang, t.key, Some(&a))
        };
        view! {
            {look.done.get().map(|d| message("form-message-success", Icon::Check, words(&d)))}
            {look.failed.get().map(|d| message("form-message-error", Icon::Alert, words(&d)))}
        }
    };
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
        may_edit.get().then(|| {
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
                        on:click=move |_| look.show(s, false)>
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
                        <button type="button" class="view t-label" on:click=move |_| look.show(Standing::ToConfirm, true)>
                            {with_n(lang, "cc-view-organisers", all.organisers())}
                        </button>
                    })}
                </div>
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
                        end=RowEnd::Chevron on_click=Callback::new(move |()| look.show(Standing::ToConfirm, true)) />
                </ListCard>
            }
        })
    };

    // Ticks are for those still to decide, by whoever may.
    let ticks = Memo::new(move |_| {
        may_edit.get()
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
        let line = if phone || look.organisers.get_untracked() {
            caption(lang, &all, &c)
        } else {
            String::new()
        };
        let sessions = if c.state == Standing::Withdrawn {
            state_name(lang, c.state)
        } else {
            sessions_line(lang, &all, &c)
        };
        let table = !phone && !look.organisers.get_untracked();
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
                    {phone.then(|| view! { <IconView icon=Icon::Chevron size=20 /> })}
                </button>
            </div>
        }
    };
    let nothing = move || {
        let lang = ui.lang.get();
        let all = ready().unwrap_or_default();
        if look.organisers.get() {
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
            let head = (!phone && !look.organisers.get_untracked()).then(|| {
                view! {
                    <div class="cc-head t-label">
                        {ticks.get_untracked().then(tick_all)}
                        <span class="cc-head-name">{tr("cc-name")}</span>
                        <span class="cc-col">{tr("cc-sessions")}</span>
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
        Callback::new(move |()| acts.on_decide.run((ticked.get_untracked(), to)))
    };
    let several = move || {
        let lang = ui.lang.get();
        let n = ticked.with(Vec::len);
        let label = with_n(lang, "cc-confirm-n", n);
        // Those held already aren't held again.
        let holds = look.view.get() != Standing::Held || look.organisers.get();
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

    // Hold and Confirm for one person.
    let decisions = move |c: &Certificate| {
        let open = matches!(c.state, Standing::ToConfirm | Standing::Held);
        let (id, held) = (StoredValue::new(c.id.clone()), c.state == Standing::Held);
        (open && may_edit.get()).then(|| {
            let off = Signal::derive(move || offline.get() || look.busy.with(Option::is_some));
            let decide = move |to: Standing| {
                Callback::new(move |()| acts.on_decide.run((vec![id.get_value()], to)))
            };
            view! {
                {(!held).then(|| view! {
                    <Button label=tr("cc-hold") kind=ButtonKind::Secondary disabled=off on_click=decide(Standing::Held) />
                })}
                <Button label=tr("cc-confirm") disabled=off on_click=decide(Standing::Confirmed) />
            }
        })
    };
    let pdf_busy = move |id: &str| {
        let id = id.to_string();
        Signal::derive(move || look.saving.with(|s| s.as_ref() == Some(&id)))
    };
    let pdf_button = move |c: &Certificate| {
        let id = StoredValue::new(c.id.clone());
        view! {
            <Button label=tr("cc-pdf") kind=ButtonKind::Quiet busy=pdf_busy(&c.id) disabled=offline
                on_click=Callback::new(move |()| acts.on_pdf.run(id.get_value())) />
        }
    };
    // Given already: what changed since, sending it again, taking it back.
    let given = move |c: &Certificate| {
        if c.state != Standing::Confirmed {
            return None;
        }
        let lang = ui.lang.get();
        let (id, name) = (
            StoredValue::new(c.id.clone()),
            StoredValue::new(c.now.name.clone()),
        );
        let withdraws = state.with(|s| matches!(s, Load::Ready(a) if a.may_withdraw));
        let changed = c.changed;
        Some(view! {
            {changed.then(|| message("", Icon::Alert, t(lang, "cc-changed", None)))}
            {c.person.is_none().then(|| {
                let said = match &c.email {
                    Some(m) => with(lang, "cc-send-yourself-to", &[("email", m.clone())]),
                    None => t(lang, "cc-send-yourself", None),
                };
                message("", Icon::Alert, said)
            })}
            {(withdraws || changed && may_edit.get()).then(|| view! {
                <div class="apl-actions">
                    {withdraws.then(|| view! {
                        <Button label=tr("cc-withdraw") kind=ButtonKind::Quiet disabled=offline
                            on_click=Callback::new(move |()| { look.quiet(); look.withdraw.show(id.get_value(), name.get_value()); }) />
                    })}
                    {(changed && may_edit.get()).then(|| view! {
                        <Button label=tr("cc-again") kind=ButtonKind::Secondary disabled=offline busy=look.again_busy
                            on_click=Callback::new(move |()| acts.on_again.run(id.get_value())) />
                    })}
                </div>
            })}
        })
    };
    let paper = move |c: &Certificate| {
        view! {
            <div class="cc-paper">
                <CertificatePaper id=c.id.clone() code=c.code.clone() now=c.now.clone()
                    pictures=look.pictures on_picture=acts.on_picture />
            </div>
        }
    };
    let about = move |c: &Certificate| {
        let lang = ui.lang.get();
        let sessions = session_rows(lang, &everything.get(), c);
        view! {
            {(!c.of_organiser() && !sessions.is_empty()).then(|| view! {
                <h3 class="t-body-strong">{tr("cc-sessions")}</h3>
                {facts(sessions)}
            })}
            <h3 class="t-body-strong">{tr("cc-history")}</h3>
            {facts(history_rows(lang, c))}
        }
    };
    let what = move |c: &Certificate| {
        let said = [
            c.of_organiser().then(|| role_name(ui.lang.get(), &c.role)),
            (c.state == Standing::Withdrawn).then(|| state_name(ui.lang.get(), c.state)),
        ];
        let line = joined(ui.lang.get(), &[said[0].as_deref(), said[1].as_deref()]);
        (!line.is_empty()).then(|| view! { <p class="apl-sub t-body">{line}</p> })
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
            if look.organisers.get() {
                "cc-organisers-title"
            } else {
                "cc-title"
            },
            None,
        )
    };
    let back = Callback::new(move |_| {
        if look.organisers.get_untracked() {
            look.show(Standing::ToConfirm, false);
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
                                <h1 class="t-large-title" dir="auto">{c.now.name.clone()}</h1>
                                {offline_note}
                                {said}
                                {what(&c)}
                                {paper(&c)}
                                {given(&c)}
                                <div class="apl-actions">{pdf_button(&c)}</div>
                                {about(&c)}
                                {move || decisions(&bar).map(|b| view! { <div class="ct-form-bar apl-bar">{b}</div> })}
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
                            {(!look.organisers.get()).then_some(views)}
                            {list}
                            {(!look.organisers.get()).then_some(organisers_row)}
                            {(!selecting).then(|| view! { <div class="apl-actions">{all_buttons}</div> })}
                            {move || (may_edit.get() && rows.with(|r| r.iter().any(|c| matches!(c.state, Standing::ToConfirm | Standing::Held)))).then(|| view! {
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
        let wide = look.organisers.get();
        Some(
            view! {
                <Inspector>
                    {look.picked.with(Option::is_some).then(|| view! {
                        <PanelClose on_close=Callback::new(move |()| look.pick(None)) />
                    })}
                    <div class="ct-pane cc-pane" class:cc-pane-wide=wide>
                        <h2 class="t-title" dir="auto">{c.now.name.clone()}</h2>
                        {what(&c)}
                        {paper(&c)}
                        {given(&c)}
                        <div class="apl-actions cc-first">{pdf_button(&c)}</div>
                        {about(&c)}
                        <div class="apl-actions">{decisions(&c)}</div>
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
                        {(!look.organisers.get()).then_some(all_buttons)}
                    </div>
                })}
                {move || (!look.organisers.get()).then_some(views)}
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
    use wameedh_supa::given::{Attended, WorkshopSession};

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
