//! P4.10 Certificates (Figma 122:19796, 122:19973, 122:20174; phone 122:31763): every
//! certificate of the club, of every workshop and of none, with the designs beside them.

use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::given::{AllCertificates, Certificate, MadeByHand, Standing};

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, ChoiceGroup, ChoiceOption, IconButton, ListCard, ListRow, RowEnd, Select,
    SelectOption, SkeletonRow, StateBlock,
};
use crate::i18n::{Sentences, t};
use crate::icons::Icon;
use crate::pdf;
use crate::screens::certificate_create::{CreateCertificate, CreateForm};
use crate::screens::certificate_forms::WithdrawSheet;
use crate::screens::certificate_paper::{layout_of, line_zone, words_of};
use crate::screens::certificate_person::{Beside, PersonActs, facts, history_rows};
use crate::screens::certificate_sheet::month_words;
use crate::screens::certificates_confirm::{Look, state_name, with};
use crate::screens::contacts::{joined, offline_line};
use crate::screens::media::month;
use crate::screens::shell::{Inspector, PanelClose, on_empty};
use crate::shared::export::{Chosen, Column, ExportForm, ExportRow, export_list, list_table};
use crate::shared::load::{Load, load_error};
use crate::shared::names::PersonName;

/// The filter's value for those of no workshop.
const NO_EVENT: &str = "none";

/// What is chosen, open and said. It outlives the page.
#[derive(Clone, Copy)]
pub struct AllLook {
    pub look: Look,
    /// A workshop's id, `NO_EVENT`, or empty for all.
    pub from: RwSignal<String>,
    /// "attendees", "organisers", "created", or empty.
    pub kind: RwSignal<String>,
    /// A `Standing`'s key, or empty.
    pub state: RwSignal<String>,
    pub create: CreateForm,
}

impl AllLook {
    pub fn new() -> Self {
        let text = || RwSignal::new(String::new());
        Self {
            look: Look::new(),
            from: text(),
            kind: text(),
            state: text(),
            create: CreateForm::new(),
        }
    }

    pub fn clear(&self) {
        self.look.clear();
        self.all_of_them();
        self.create.clear();
    }

    fn all_of_them(&self) {
        for f in [self.from, self.kind, self.state] {
            f.set(String::new());
        }
    }

    pub fn rows(&self, all: &AllCertificates) -> Vec<Certificate> {
        let (from, kind, state) = (self.from.get(), self.kind.get(), self.state.get());
        let fits = |c: &&Certificate| {
            (from.is_empty() || c.workshop.as_deref().unwrap_or(NO_EVENT) == from)
                && (kind.is_empty() || kind_of(c) == kind)
                && (state.is_empty() || c.state.key() == state)
        };
        all.certificates.iter().filter(fits).cloned().collect()
    }
}

#[derive(Clone, Copy)]
pub struct Acts {
    pub person: PersonActs,
    pub on_withdraw: Callback<()>,
    pub on_create: Callback<MadeByHand>,
    /// Sends a file for a new one's check page: its row, and the file.
    pub on_file: Callback<(u32, web_sys::File)>,
    /// A new design, from Create.
    pub on_upload: Callback<()>,
    /// The PDFs of the rows shown.
    pub on_zip: Callback<Vec<Certificate>>,
    /// To a workshop's certificates to confirm.
    pub on_confirm: Callback<String>,
    pub on_retry: Callback<()>,
    pub on_back: Callback<()>,
}

fn kind_of(c: &Certificate) -> &'static str {
    match c.role.as_str() {
        "special" => "created",
        _ if c.of_organiser() => "organisers",
        _ => "attendees",
    }
}

/// "took part in Embedded Systems": what it says, without the month, which is in its own
/// column.
fn says(c: &Certificate) -> String {
    let line = c.now.line.clone().unwrap_or_else(|| {
        let words = words_of(&c.code, &c.now);
        line_zone(&layout_of(&c.now)).map_or_else(String::new, |z| words.fill(&z.text()))
    });
    let month = format!(", {}", month_words(&c.now.month));
    line.strip_suffix(&month).unwrap_or(&line).to_string()
}

fn from_of(lang: Lang, c: &Certificate) -> String {
    match c.workshop {
        Some(_) => c.now.about.clone(),
        None => t(lang, "ca-no-event", None),
    }
}

fn day_of(lang: Lang, c: &Certificate) -> String {
    month(lang, &format!("{}-01", c.now.month))
}

pub const PARTS: [&str; 8] = [
    "ca-certificate",
    "ca-from",
    "ca-date",
    "cc-state",
    "cc-student-id",
    "cc-code",
    "cc-email",
    "cc-reason",
];

fn table(c: &Chosen, rows: &[&Certificate]) -> pdf::Table {
    use pdf::Look::{Code, Name, Plain};
    let lang = c.lang;
    let columns: [Column<Certificate>; 9] = [
        ("cc-name", 150.0, Name, &|c| c.now.name.clone()),
        ("ca-certificate", 190.0, Plain, &says),
        ("ca-from", 120.0, Plain, &|c| from_of(lang, c)),
        ("ca-date", 70.0, Plain, &|c| day_of(lang, c)),
        ("cc-state", 80.0, Plain, &|c| state_name(lang, c.state)),
        ("cc-student-id", 95.0, Plain, &|c| {
            c.student_id.clone().unwrap_or_default()
        }),
        ("cc-code", 90.0, Code, &|c| c.code.clone()),
        ("cc-email", 130.0, Plain, &|c| {
            c.email.clone().unwrap_or_default()
        }),
        ("cc-reason", 150.0, Plain, &|c| {
            c.reason.clone().unwrap_or_default()
        }),
    ];
    list_table(
        c,
        "cc-export-title",
        String::new(),
        "cc-name",
        rows,
        &columns,
    )
}

/// Certificates or Designs, for whoever has both powers.
#[derive(Clone, Copy)]
pub struct Tabs {
    /// The one chosen: "all", "designs" or "feedback".
    pub view: RwSignal<String>,
    /// Which of the three the reader's powers open.
    pub opens: Signal<[bool; 3]>,
}

const TABS: [(&str, &str); 3] = [
    ("all", "ca-tab-all"),
    ("designs", "ca-tab-designs"),
    ("feedback", "we-part-feedback"),
];

impl Tabs {
    /// What shows: the one chosen, or the first the reader can open.
    pub fn which(self) -> &'static str {
        let opens = self.opens.get();
        let mut open = TABS.iter().zip(opens).filter(|x| x.1).map(|x| x.0.0);
        let first = open.clone().next().unwrap_or("all");
        self.view.with(|v| open.find(|t| t == v)).unwrap_or(first)
    }

    /// The tabs, for whoever has more than one.
    pub fn row(self) -> impl IntoView {
        let ui = expect_context::<Ui>();
        // The one that shows is lit, chosen or not.
        let lit = RwSignal::new(untrack(|| self.which()).to_string());
        Effect::new(move |_| {
            let now = self.which();
            if lit.with_untracked(|l| l != now) {
                lit.set(now.into());
            }
        });
        Effect::new(move |was: Option<String>| {
            let now = lit.get();
            if was.is_some_and(|w| w != now) && untrack(|| self.which()) != now {
                self.view.set(now.clone());
            }
            now
        });
        let options = Signal::derive(move || {
            let lang = ui.lang.get();
            TABS.iter()
                .zip(self.opens.get())
                .filter(|x| x.1)
                .map(|(x, _)| ChoiceOption {
                    value: x.0.into(),
                    label: t(lang, x.1, None),
                })
                .collect::<Vec<_>>()
        });
        move || {
            (self.opens.with(|o| o.iter().filter(|x| **x).count()) > 1).then(|| {
                view! {
                    <div class="cd-no-label ca-tabs">
                        <ChoiceGroup label=Signal::derive(move || t(ui.lang.get(), "ca-tabs", None)) options=options value=lit />
                    </div>
                }
            })
        }
    }
}

#[component]
pub fn CertificatesAll(
    #[prop(into)] state: Signal<Load<AllCertificates>>,
    look: AllLook,
    acts: Acts,
    offline: Signal<bool>,
    loaded_at: Signal<Option<String>>,
    tabs: Tabs,
    #[prop(into)] can_upload: Signal<bool>,
    phone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |key: &'static str| Signal::derive(move || t(ui.lang.get(), key, None));
    let all = Memo::new(move |_| {
        state.with(|s| match s {
            Load::Ready(a) => a.clone(),
            _ => AllCertificates::default(),
        })
    });
    let ready = Memo::new(move |_| state.with(|s| matches!(s, Load::Ready(_))));
    let may_create = Memo::new(move |_| all.with(|a| a.may_create));
    let withdraws = Memo::new(move |_| all.with(|a| a.may_withdraw));
    let any = Memo::new(move |_| all.with(|a| !a.certificates.is_empty()));
    let rows = Memo::new(move |_| all.with(|a| look.rows(a)));
    let one = look.look;
    let open_one = Memo::new(move |_| {
        let id = one.picked.get()?;
        all.with(|a| a.certificates.iter().find(|c| c.id == id).cloned())
    });
    let person = Beside {
        ui,
        look: one,
        acts: acts.person,
        offline,
    };
    let export = ExportForm::new("all-certificates", &PARTS);

    // The workshops there are certificates of, the latest first, then those of none.
    let places = Signal::derive(move || {
        let lang = ui.lang.get();
        let mut seen = std::collections::HashSet::new();
        let mut options = vec![(String::new(), t(lang, "ca-all", None))];
        let mut none = false;
        all.with(|a| {
            for c in &a.certificates {
                match &c.workshop {
                    None => none = true,
                    Some(w) if seen.insert(w.clone()) => {
                        let line = with(lang, "ca-workshop-in", &[("month", day_of(lang, c))]);
                        options.push((w.clone(), format!("{}\n{line}", c.now.about)));
                    }
                    Some(_) => {}
                }
            }
        });
        if none {
            let line = format!(
                "{}\n{}",
                t(lang, "ca-no-event", None),
                t(lang, "ca-no-event-line", None)
            );
            options.push((NO_EVENT.into(), line));
        }
        options
            .into_iter()
            .map(|(value, label)| SelectOption { value, label })
            .collect::<Vec<_>>()
    });
    let place = Memo::new(move |_| {
        let id = look.from.get();
        places
            .get()
            .into_iter()
            .find(|p| p.value == id)
            .map(|p| p.label.lines().next().unwrap_or_default().to_string())
            .unwrap_or_default()
    });
    let kinds = Signal::derive(move || {
        let lang = ui.lang.get();
        [
            ("", "ca-all"),
            ("attendees", "ca-attendees"),
            ("organisers", "cc-organisers"),
            ("created", "ca-created-kind"),
        ]
        .map(|(value, key)| SelectOption {
            value: value.into(),
            label: t(lang, key, None),
        })
        .to_vec()
    });
    let states = Signal::derive(move || {
        let lang = ui.lang.get();
        std::iter::once(SelectOption {
            value: String::new(),
            label: t(lang, "ca-all", None),
        })
        .chain(
            [
                Standing::ToConfirm,
                Standing::Held,
                Standing::Confirmed,
                Standing::Withdrawn,
            ]
            .map(|s| SelectOption {
                value: s.key().into(),
                label: state_name(lang, s),
            }),
        )
        .collect::<Vec<_>>()
    });
    let from_select = move || {
        view! {
            <Select label=tr("ca-from-label") options=places value=look.from search=tr("ca-search")
                shown=Signal::derive(move || Some(place.get())) />
        }
    };
    let filters = move || {
        view! {
            <div class="ca-filters">
                <div class="ca-from">{from_select()}</div>
                <div class="ca-filter"><Select label=tr("ca-kind") options=kinds value=look.kind /></div>
                <div class="ca-filter"><Select label=tr("cc-state") options=states value=look.state /></div>
                {move || {
                    let w = look.from.get();
                    (!w.is_empty() && w != NO_EVENT).then(|| view! {
                        <Button label=tr("cc-title") kind=ButtonKind::Secondary
                            on_click=Callback::new(move |()| acts.on_confirm.run(w.clone())) />
                    })
                }}
            </div>
        }
    };

    let nothing = move || {
        let lang = ui.lang.get();
        if !any.get() {
            let body = if may_create.get() {
                "ca-none-create"
            } else {
                "ca-none-body"
            };
            return view! {
                <StateBlock icon=Icon::Workshop title=t(lang, "cc-none", None) body=t(lang, body, None) />
            }
            .into_any();
        }
        // "Roboko 2027 has no confirmed certificates yet": only when that is all that is asked.
        let body = if !look.from.with(String::is_empty) && look.kind.with(String::is_empty) {
            with(
                lang,
                "ca-no-match-body",
                &[
                    ("what", place.get()),
                    ("state", look.state.get().replace('_', "-")),
                ],
            )
        } else {
            String::new()
        };
        view! {
            <StateBlock icon=Icon::Workshop title=t(lang, "ca-no-match", None) body=body
                action=Box::new(move || view! {
                    <Button label=tr("ca-clear") kind=ButtonKind::Secondary
                        on_click=Callback::new(move |()| look.all_of_them()) />
                }.into_any()) />
        }
        .into_any()
    };
    let pick = move |id: String| {
        one.quiet();
        one.picked.set(Some(id));
    };
    let table_row = move |c: Certificate| {
        let lang = ui.lang.get_untracked();
        let id = StoredValue::new(c.id.clone());
        let on = Memo::new(move |_| {
            one.picked
                .with(|p| id.with_value(|id| p.as_ref() == Some(id)))
        });
        view! {
            <div class="apl-tr ca-tr t-body" role="row" class:apl-tr-on=on on:click=move |_| pick(id.get_value())>
                <span role="cell" class="apl-td-name">
                    <button type="button" class="apl-name t-body-strong" dir="auto"
                        aria-current=move || on.get().then_some("true")>{c.now.name.clone()}</button>
                </span>
                <span role="cell" class="apl-td" dir="auto">{says(&c)}</span>
                <span role="cell" class="apl-td ca-more" dir="auto">{from_of(lang, &c)}</span>
                <span role="cell" class="apl-td ca-more">{day_of(lang, &c)}</span>
                <span role="cell" class="apl-td">{state_name(lang, c.state)}</span>
            </div>
        }
    };
    let phone_row = move |c: Certificate| {
        let lang = ui.lang.get_untracked();
        let state = (c.state != Standing::Confirmed).then(|| state_name(lang, c.state));
        let line = [Some(says(&c)), state]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .sentences();
        let id = c.id.clone();
        view! {
            <ListRow title=c.now.name.clone() caption=line end=RowEnd::Chevron
                on_click=Callback::new(move |()| pick(id.clone())) />
        }
    };
    let list = move || {
        let lang = ui.lang.get();
        if let Some(code) = state.with(|s| match s {
            Load::Error(c) => Some(c.clone()),
            _ => None,
        }) {
            return load_error(lang, "ca-error", code, acts.on_retry);
        }
        if !ready.get() {
            return view! {
                <ListCard>{(0..6).map(|_| view! { <SkeletonRow /> }).collect_view()}</ListCard>
            }
            .into_any();
        }
        let rows = rows.get();
        if rows.is_empty() {
            return nothing();
        }
        if phone {
            return view! { <ListCard>{rows.into_iter().map(phone_row).collect_view()}</ListCard> }
                .into_any();
        }
        view! {
            <div class="apl-table-box">
                <div role="table" aria-label=tr("tool-certificates")>
                    <div class="apl-tr apl-th ca-tr t-label" role="row">
                        <span role="columnheader">{tr("cc-name")}</span>
                        <span role="columnheader">{tr("ca-certificate")}</span>
                        <span role="columnheader" class="ca-more">{tr("ca-from")}</span>
                        <span role="columnheader" class="ca-more">{tr("ca-date")}</span>
                        <span role="columnheader">{tr("cc-state")}</span>
                    </div>
                    {rows.into_iter().map(table_row).collect_view()}
                </div>
            </div>
        }
        .into_any()
    };

    let about = move |c: &Certificate| {
        let lang = ui.lang.get();
        let mut rows = vec![
            (
                t(lang, "ca-from", None),
                joined(lang, &[Some(&from_of(lang, c)), Some(&day_of(lang, c))]),
            ),
            (t(lang, "cc-state", None), state_name(lang, c.state)),
        ];
        rows.extend(history_rows(lang, c));
        facts(rows)
    };
    let said = move || person.said();
    let offline_note =
        move || (offline.get() && any.get()).then(|| offline_line(ui.lang.get(), loaded_at.get()));
    let start = Callback::new(move |()| {
        one.quiet();
        look.create.show();
    });
    let sheets = move || {
        view! {
            <WithdrawSheet form=one.withdraw on_withdraw=acts.on_withdraw />
            {export_list(export, rows.into(), "cc-n-certificates",
                move |lang, c: &Certificate| ExportRow {
                    id: c.id.clone(),
                    title: c.now.name.clone(),
                    line: joined(lang, &[Some(&says(c)), Some(&state_name(lang, c.state))]),
                },
                table)}
        }
    };
    if phone {
        return view! {
            {move || {
                if look.create.add.open.get() {
                    return view! {
                        <CreateCertificate form=look.create all=all.into() on_create=acts.on_create on_upload=acts.on_upload can_upload=can_upload on_file=acts.on_file offline=offline phone=true />
                    }.into_any();
                }
                if let Some(c) = open_one.get() {
                    let bar = c.clone();
                    let may = c.may_edit;
                    return view! {
                        <div class="ct apl ct-phone cc">
                            <div class="auth-nav give-nav ct-nav">
                                <IconButton icon=Icon::Back label=tr("go-back") on_click=Callback::new(move |_| one.pick(None)) />
                            </div>
                            <div class="ct-page">
                                <h1 class="t-large-title" dir="auto"><PersonName id=c.person.clone() name=c.now.name.clone() /></h1>
                                {offline_note}
                                {said}
                                {person.paper(&c)}
                                {person.members(&c)}
                                {person.given(&c, c.may_confirm, withdraws.get())}
                                {about(&c)}
                                {person.change_rows(&c, may)}
                                <div class="apl-actions">{person.pdf_button(&c)}</div>
                                {move || person.decisions(&bar, bar.may_confirm).map(|b| view! { <div class="ct-form-bar apl-bar">{b}</div> })}
                            </div>
                        </div>
                    }.into_any();
                }
                view! {
                    <div class="ct apl ct-phone cc">
                        <div class="auth-nav give-nav ct-nav">
                            <IconButton icon=Icon::Back label=tr("go-back") on_click=acts.on_back />
                        </div>
                        <div class="ct-page ca-page">
                            <h1 class="t-large-title">{tr("tool-certificates")}</h1>
                            {tabs.row()}
                            {offline_note}
                            {said}
                            {move || (ready.get() && any.get()).then(from_select)}
                            {list}
                            {move || may_create.get().then(|| view! {
                                <div class="ct-form-bar"><Button label=tr("ca-create") disabled=offline on_click=start /></div>
                            })}
                        </div>
                    </div>
                }.into_any()
            }}
            {sheets()}
        }
        .into_any();
    }

    let zip_label = Signal::derive(move || {
        let lang = ui.lang.get();
        match one.zipping.get() {
            Some((n, all)) => with(
                lang,
                "cc-making-pdfs",
                &[("n", n.to_string()), ("all", all.to_string())],
            ),
            None => t(lang, "ca-pdfs", None),
        }
    });
    let no_rows = Memo::new(move |_| rows.with(Vec::is_empty));
    let pane = move || {
        let c = open_one.get()?;
        let may = c.may_edit;
        Some(view! {
            <Inspector>
                <PanelClose on_close=Callback::new(move |()| one.pick(None)) />
                <div class="ct-pane cc-pane">
                    <h2 class="t-title" dir="auto"><PersonName id=c.person.clone() name=c.now.name.clone() /></h2>
                    {person.what(&c)}
                    {person.paper(&c)}
                    {person.members(&c)}
                    {person.given(&c, c.may_confirm, withdraws.get())}
                    <div class="apl-actions cc-first">{person.change_buttons(&c, may)}{person.check_button(&c)}{person.pdf_button(&c)}</div>
                    {about(&c)}
                    <div class="apl-actions">{person.decisions(&c, c.may_confirm)}</div>
                </div>
            </Inspector>
        })
    };
    let list_page = move || {
        view! {
            <div class="ct apl cc ca pc-main" class:ca-beside=move || open_one.with(Option::is_some)
                on:click=move |ev| if on_empty(&ev) { one.pick(None) }>
                <section class="ca-main">
                    <div class="cs-head">
                        <h1 class="t-large-title">{tr("tool-certificates")}</h1>
                        <div class="ca-acts">
                            <Button label=tr("cc-export") kind=ButtonKind::Quiet disabled=no_rows
                                on_click=Callback::new(move |()| export.start(String::new())) />
                            <Button label=zip_label kind=ButtonKind::Quiet
                                disabled=Signal::derive(move || offline.get() || no_rows.get() || one.zipping.with(Option::is_some))
                                on_click=Callback::new(move |()| acts.on_zip.run(rows.get_untracked())) />
                            {move || may_create.get().then(|| view! {
                                <Button label=tr("ca-create") disabled=offline on_click=start />
                            })}
                        </div>
                    </div>
                    {tabs.row()}
                    {offline_note}
                    {said}
                    {filters()}
                    {list}
                </section>
                {pane}
            </div>
            {sheets()}
        }
        .into_any()
    };
    // Create is a page over the list.
    (move || {
        if look.create.add.open.get() {
            return view! {
                <CreateCertificate form=look.create all=all.into() on_create=acts.on_create on_upload=acts.on_upload
                    can_upload=can_upload on_file=acts.on_file offline=offline phone=false />
            }
            .into_any();
        }
        list_page()
    })
    .into_any()
}

/// `#certall-*`.
#[cfg(debug_assertions)]
#[component]
pub fn Preview(state: String) -> impl IntoView {
    use wameedh_supa::certificates::{Design, ForWorkshop};
    use wameedh_supa::given::NewMember;
    use wameedh_supa::given::Shown;
    use wameedh_supa::people::FoundPerson;
    let look = AllLook::new();
    let kind = state.as_str();
    let one = |i: usize,
               name: &str,
               about: &str,
               workshop: Option<&str>,
               month: &str,
               role: &str,
               line: Option<&str>,
               state: Standing| Certificate {
        id: format!("c{i}"),
        code: format!("W-{}-{:04}", &month[..4], 140 + i),
        person: Some(format!("p{i}")),
        side: if role == "instructor" {
            "organiser"
        } else {
            "attendee"
        }
        .into(),
        role: role.into(),
        state,
        auto: line.is_none(),
        workshop: workshop.map(Into::into),
        may_edit: kind != "readonly",
        may_confirm: kind != "readonly",
        now: Shown {
            name: name.into(),
            about: about.into(),
            month: month.into(),
            role: role.into(),
            line: line.map(Into::into),
            president: Some("Yacine Ouali".into()),
            ..Shown::default()
        },
        made: format!("{month}-13T17:00"),
        profile_name: Some(name.into()),
        ..Certificate::default()
    };
    use Standing::{Confirmed, Held, ToConfirm};
    let embedded = "Embedded Systems";
    let mut all = AllCertificates {
        may_create: kind != "readonly",
        may_confirm: kind != "readonly",
        may_withdraw: false,
        certificates: vec![
            one(
                1,
                "Yanis Amrani",
                "",
                None,
                "2027-02",
                "special",
                Some("placed second at the National Arduino Challenge"),
                Confirmed,
            ),
            one(
                2,
                "Imane Cherif",
                "Wameedh Expo 2027",
                Some("x"),
                "2027-04",
                "special",
                Some("exhibited at Wameedh Expo 2027"),
                ToConfirm,
            ),
            one(
                3,
                "Team Ohm",
                "Robotics contest",
                Some("r"),
                "2027-03",
                "special",
                Some("won first place in the Robotics contest"),
                Confirmed,
            ),
            one(
                4,
                "Lina Kaci",
                embedded,
                Some("e"),
                "2026-12",
                "instructor",
                Some("taught Embedded Systems, December 2026"),
                Confirmed,
            ),
            one(
                5,
                "Amina Belkacem",
                embedded,
                Some("e"),
                "2026-12",
                "attendee",
                None,
                Confirmed,
            ),
            one(
                6,
                "Karim Ait Ali",
                embedded,
                Some("e"),
                "2026-12",
                "attendee",
                None,
                Held,
            ),
        ],
        workshops: vec![ForWorkshop {
            id: "e".into(),
            name: embedded.into(),
            month: Some("2026-12".into()),
            design: None,
        }],
        designs: vec![Design {
            id: "d".into(),
            name: "Achievement, dark".into(),
            layout: wameedh_supa::certificates::Layout::first(true),
            ..Design::default()
        }],
        president: Some("Yacine Ouali".into()),
        ..AllCertificates::default()
    };
    let tabs = Tabs {
        view: RwSignal::new("all".to_string()),
        opens: Signal::stored([true, true, true]),
    };
    match kind {
        "event" => look.from.set("e".into()),
        "one" => look.look.picked.set(Some("c6".into())),
        "nomatch" => {
            look.from.set("e".into());
            look.state.set("withdrawn".into());
        }
        "empty" => all.certificates.clear(),
        "created" => look.look.done.set(Some(super::certificates_confirm::Told {
            key: "ca-created",
            name: "Yanis Amrani".into(),
            ..Default::default()
        })),
        k if k.starts_with("create") => {
            let f = look.create;
            f.show();
            f.desk
                .page
                .set(Some(super::certificate_design::sample_page()));
            if k != "createmissing" {
                f.add.person.set(Some(FoundPerson {
                    id: "p1".into(),
                    name: "Yanis Amrani".into(),
                    username: Some("yanis.a".into()),
                    ..Default::default()
                }));
                f.add
                    .reason
                    .set("Represented the club at the National Arduino Challenge in Oran and placed second".into());
                request_animation_frame(move || {
                    let _ = f.add.line.try_set(
                        "placed second at the National Arduino Challenge, Oran, February 2027"
                            .into(),
                    );
                });
            }
            match k {
                "createmissing" => f.add.pressed.set(true),
                "createteam" | "createteammissing" | "createmember" => {
                    f.kind.set(super::certificate_create::TEAM.into());
                    if k == "createteammissing" {
                        f.add.pressed.set(true);
                    } else {
                        f.team.set("Team Ohm".into());
                        let one = |name: &str, person: Option<&str>, n: &str| NewMember {
                            person: person.map(Into::into),
                            name: name.into(),
                            student_id: Some(n.into()),
                        };
                        f.members.set(vec![
                            one("Yanis Amrani", Some("p1"), "202331204410"),
                            one("Lydia Ferhat", Some("p2"), "202431208872"),
                            one("Sofiane Kaci", None, "202331201935"),
                        ]);
                        f.text.set(
                            "A line-following robot built in three weeks. Second of 34 teams"
                                .into(),
                        );
                        f.files.fill(None, Some(team_files()));
                    }
                    if k == "createmember" {
                        f.member.show();
                    }
                }
                "createno" => f.add.account.set("no".into()),
                "createpreview" => f.previewing.set(true),
                "createdesign" => {
                    f.design.set("d".into());
                    f.previewing.set(true);
                }
                "creating" => f.add.busy.set(true),
                "createfailed" => f.add.failed.set(Some("D-500".into())),
                _ => {}
            }
        }
        _ => {}
    }
    if kind == "creating" {
        look.create.show();
        look.create.add.busy.set(true);
    }
    let now = RwSignal::new(match kind {
        "loading" => Load::Loading,
        "error" => Load::Error("D-503".into()),
        _ => Load::Ready(all),
    });
    let nothing = Callback::new(|()| ());
    let acts = Acts {
        person: super::certificates_confirm_sample::person_acts(),
        on_withdraw: nothing,
        on_create: Callback::new(|_| ()),
        on_file: Callback::new(|_| ()),
        on_upload: nothing,
        on_zip: Callback::new(|_| ()),
        on_confirm: Callback::new(|_| ()),
        on_retry: nothing,
        on_back: nothing,
    };
    let offline = kind == "offline";
    super::door::sample::framed("certificates", move |phone| {
        view! {
            <CertificatesAll state=now look=look acts=acts offline=Signal::stored(offline) tabs=tabs can_upload=Signal::stored(true)
                loaded_at=Signal::stored(offline.then(|| "09:40".to_string())) phone=phone />
        }
        .into_any()
    })
}

/// Figma's Team Ohm (124:21947).
#[cfg(debug_assertions)]
fn team_files() -> Vec<wameedh_supa::session_content::Attached> {
    use wameedh_supa::session_content::Attached;
    let file = |name: &str, size: u64| Attached {
        file: Some(name.into()),
        name: Some(name.into()),
        size: Some(size),
        ..Attached::default()
    };
    vec![
        file("podium.jpg", 2_000_000),
        Attached {
            link: Some("https://github.com/wameedh-ohm/line-follower".into()),
            name: Some("wameedh-ohm/line-follower".into()),
            ..Attached::default()
        },
        file("results-oran-2027.pdf", 300_000),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use wameedh_supa::given::Shown;

    fn one(role: &str, side: &str, line: Option<&str>) -> Certificate {
        Certificate {
            role: role.into(),
            side: side.into(),
            workshop: Some("w".into()),
            now: Shown {
                name: "Sara Meziane".into(),
                about: "Embedded Systems".into(),
                month: "2026-12".into(),
                line: line.map(Into::into),
                ..Shown::default()
            },
            ..Certificate::default()
        }
    }

    #[test]
    fn what_it_says_without_its_month() {
        assert_eq!(
            says(&one("attendee", "attendee", None)),
            "took part in Embedded Systems"
        );
        let taught = one(
            "instructor",
            "organiser",
            Some("taught Embedded Systems, December 2026"),
        );
        assert_eq!(says(&taught), "taught Embedded Systems");
        let own = one("special", "attendee", Some("won, Oran, February 2027"));
        assert_eq!(says(&own), "won, Oran, February 2027");
    }

    #[test]
    fn kinds_leave_nobody_out() {
        assert_eq!(kind_of(&one("special", "attendee", None)), "created");
        assert_eq!(kind_of(&one("speaker", "organiser", None)), "organisers");
        assert_eq!(kind_of(&one("attendee", "attendee", None)), "attendees");
    }
}
