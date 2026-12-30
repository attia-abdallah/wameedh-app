//! P2.13 Workshop team (phone 457:37716, PC 80:1035): who runs the workshop, what each one is
//! in it, and what they may do there. A row opens the person: their part, their groups and
//! sessions, and, for who may give powers, those of this workshop.

use std::collections::BTreeMap;

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::people::{FoundPerson, Parts};
use wameedh_supa::team::{Member, Team, TeamPower};

use crate::app::Ui;
use crate::controls::menu::MANY_SEP;
use crate::controls::{
    Button, ButtonKind, Checkbox, Select, SelectOption, Sheet, SkeletonRow, StateBlock, Switch,
    TextField,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::contacts::{not_loaded, offline_line};
use crate::screens::door::Head;
use crate::screens::no_posts::Finder;
use crate::screens::tagging::PersonSearch;
use crate::shared::load::Load;

pub type TeamState = Load<Team>;

/// The app's own words for a part; anything else shows as written.
pub const ROLES: [&str; 4] = ["instructor", "teacher", "organiser", "volunteer"];
/// "Something else" in the choice of a part.
const OWN: &str = "own";

fn comma(lang: Lang) -> &'static str {
    if lang == Lang::Ar { "، " } else { ", " }
}

fn with(pairs: &[(&'static str, String)]) -> FluentArgs<'static> {
    let mut a = FluentArgs::new();
    for (k, v) in pairs {
        a.set(*k, v.clone());
    }
    a
}

/// "A", "A and B", "A, B and C".
fn joined(lang: Lang, all: &[String]) -> String {
    match all {
        [] => String::new(),
        [one] => one.clone(),
        [first @ .., last] => t(
            lang,
            "tm-and",
            Some(&with(&[
                ("first", first.join(comma(lang))),
                ("last", last.clone()),
            ])),
        ),
    }
}

/// What someone is: "Lead, instructor of group A", "Teacher, sessions 1 and 3", "Mentor of
/// team 2". Empty when nobody said.
pub fn part(lang: Lang, team: &Team, m: &Member) -> String {
    let mut said: Vec<String> = Vec::new();
    if m.lead {
        said.push(t(lang, "tm-lead", None));
    }
    let groups: Vec<String> = team
        .groups
        .iter()
        .filter(|g| m.groups.contains(&g.id))
        .map(|g| g.name.clone())
        .collect();
    let sessions: Vec<String> = team
        .sessions
        .iter()
        .enumerate()
        .filter(|(_, s)| m.sessions.contains(&s.id))
        .map(|(i, _)| (i + 1).to_string())
        .collect();
    if let Some(role) = &m.role {
        // Only the first word of the line takes a capital.
        let inside = if said.is_empty() { "" } else { "-in" };
        if ROLES.contains(&role.as_str()) {
            said.push(if role == "instructor" && !groups.is_empty() {
                let mut a = with(&[("groups", joined(lang, &groups))]);
                a.set("n", groups.len() as u32);
                t(lang, &format!("tm-instructor-of{inside}"), Some(&a))
            } else {
                t(lang, &format!("tm-{role}{inside}"), None)
            });
        } else {
            said.push(role.clone());
        }
    }
    if !sessions.is_empty() {
        let mut a = with(&[("sessions", joined(lang, &sessions))]);
        a.set("n", sessions.len() as u32);
        said.push(t(lang, "tm-sessions", Some(&a)));
    }
    if !m.mentors.is_empty() {
        let names: Vec<String> = m
            .mentors
            .iter()
            .map(|x| x.name.clone().unwrap_or_else(|| x.n.to_string()))
            .collect();
        let mut a = with(&[("teams", joined(lang, &names))]);
        a.set("n", names.len() as u32);
        let inside = if said.is_empty() { "" } else { "-in" };
        said.push(t(lang, &format!("tm-mentor{inside}"), Some(&a)));
    }
    said.extend(
        m.titles
            .iter()
            .map(|x| crate::screens::people::title_name(lang, x.builtin.as_deref(), &x.name)),
    );
    said.join(comma(lang))
}

/// "All workshop powers", "Attendance, messages (view)"; none when they hold nothing here.
pub fn may_do(lang: Lang, team: &Team, m: &Member) -> Option<String> {
    if m.lead {
        return Some(t(lang, "tm-all-powers", None));
    }
    let named: Vec<String> = team
        .powers
        .iter()
        .filter_map(|p| {
            let parts = m.powers.get(&p.key)?;
            let name = p.name.pick(lang.tag()).to_string();
            match (parts.view, parts.edit) {
                (_, true) => Some(name),
                (true, false) => Some(t(lang, "tm-view-only", Some(&with(&[("power", name)])))),
                _ => None,
            }
        })
        .collect();
    (!named.is_empty()).then(|| named.join(comma(lang)))
}

#[derive(Clone, Copy)]
pub struct Look {
    pub open: RwSignal<bool>,
    pub finder: Finder,
    /// Who is being added or changed; none while a new one is looked for.
    pub who: RwSignal<Option<Member>>,
    pub new: RwSignal<bool>,
    pub role: RwSignal<String>,
    pub own: RwSignal<String>,
    pub groups: RwSignal<String>,
    pub sessions: RwSignal<String>,
    pub lead: RwSignal<bool>,
    pub powers: RwSignal<BTreeMap<String, Parts>>,
    pub busy: RwSignal<bool>,
    pub failed: RwSignal<Option<String>>,
    pub removing: RwSignal<bool>,
    /// Removing went wrong: said on the page (142:51589).
    pub not_done: RwSignal<Option<String>>,
}

impl Look {
    pub fn new() -> Self {
        Self {
            open: RwSignal::new(false),
            finder: Finder::new(),
            who: RwSignal::new(None),
            new: RwSignal::new(false),
            role: RwSignal::new(String::new()),
            own: RwSignal::new(String::new()),
            groups: RwSignal::new(String::new()),
            sessions: RwSignal::new(String::new()),
            lead: RwSignal::new(false),
            powers: RwSignal::new(BTreeMap::new()),
            busy: RwSignal::new(false),
            failed: RwSignal::new(None),
            removing: RwSignal::new(false),
            not_done: RwSignal::new(None),
        }
    }
    pub fn clear(&self) {
        self.open.set(false);
        self.removing.set(false);
        self.not_done.set(None);
        self.fill(None);
    }
    fn fill(&self, m: Option<Member>) {
        let one = m.clone().unwrap_or_default();
        let role = one.role.unwrap_or_default();
        let known = role.is_empty() || ROLES.contains(&role.as_str());
        self.own
            .set(if known { String::new() } else { role.clone() });
        self.role.set(if known { role } else { OWN.into() });
        self.groups.set(one.groups.join(MANY_SEP));
        self.sessions.set(one.sessions.join(MANY_SEP));
        self.lead.set(one.lead);
        self.powers.set(one.powers);
        self.busy.set(false);
        self.failed.set(None);
        self.finder.words.set(String::new());
        self.finder.found.set(Vec::new());
        self.finder.none.set(false);
        self.who.set(m);
    }
    pub fn add(&self) {
        self.not_done.set(None);
        self.fill(None);
        self.new.set(true);
        self.open.set(true);
    }
    pub fn change(&self, m: Member) {
        self.not_done.set(None);
        self.fill(Some(m));
        self.new.set(false);
        self.open.set(true);
    }
    /// The person as the form says now.
    pub fn said(&self) -> Option<Member> {
        let mut m = self.who.get_untracked()?;
        let role = self.role.get_untracked();
        m.role = Some(if role == OWN {
            self.own.get_untracked().trim().to_string()
        } else {
            role
        })
        .filter(|r| !r.is_empty());
        let list = |s: RwSignal<String>| {
            s.with_untracked(|s| {
                s.split(MANY_SEP)
                    .filter(|x| !x.is_empty())
                    .map(String::from)
                    .collect::<Vec<_>>()
            })
        };
        m.groups = if m.role.as_deref() == Some("instructor") {
            list(self.groups)
        } else {
            Vec::new()
        };
        m.sessions = list(self.sessions);
        m.lead = self.lead.get_untracked();
        m.powers = self.powers.get_untracked();
        Some(m)
    }
}

#[component]
pub fn TeamPage(
    #[prop(into)] state: Signal<TeamState>,
    look: Look,
    #[prop(into)] offline: Signal<bool>,
    #[prop(into)] loaded_at: Signal<Option<String>>,
    on_save: Callback<Member>,
    on_remove: Callback<String>,
    on_retry: Callback<()>,
    on_back: Callback<()>,
    phone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |key: &'static str| Signal::derive(move || t(ui.lang.get(), key, None));
    let team = Memo::new(move |_| match state.get() {
        Load::Ready(all) => all,
        _ => Team::default(),
    });
    let ready = Memo::new(move |_| state.with(|s| matches!(s, Load::Ready(_))));
    let may = Memo::new(move |_| ready.get() && team.with(|a| a.may_edit) && !offline.get());
    let add = move || {
        view! { <Button label=tr("tm-add") on_click=Callback::new(move |()| look.add()) /> }
    };
    let row = move |all: &Team, m: &Member| {
        let lang = ui.lang.get();
        let said = part(lang, all, m);
        let title = if said.is_empty() {
            m.name.clone()
        } else {
            t(
                lang,
                "tm-row",
                Some(&with(&[("name", m.name.clone()), ("part", said)])),
            )
        };
        let text = view! {
            <span class="row-text">
                <span class="row-title t-body">{title}</span>
                {may_do(lang, all, m).map(|l| view! { <span class="row-caption t-label-regular">{l}</span> })}
            </span>
        };
        if !may.get() {
            return view! { <li class="row ci-row">{text}</li> }.into_any();
        }
        let one = m.clone();
        view! {
            <li class="at-row">
                <button type="button" class="row row-button" aria-haspopup="dialog" on:click=move |_| look.change(one.clone())>
                    {text}
                    <IconView icon=Icon::ChevronDown size=20 />
                </button>
            </li>
        }
        .into_any()
    };
    let list = move || {
        team.with(|all| {
            if all.people.is_empty() {
                return view! {
                    <StateBlock icon=Icon::People title=tr("tm-none") body=tr("tm-none-body") />
                }
                .into_any();
            }
            view! { <ul class="list-card ci-list">{all.people.iter().map(|m| row(all, m)).collect_view()}</ul> }.into_any()
        })
    };
    view! {
        <div class="wm mw" class:wm-phone=phone>
            {if phone {
                view! { <Head title=tr("tm-title") on_back=on_back phone=phone /> }.into_any()
            } else {
                view! {
                    <Head title=tr("tm-title") on_back=on_back phone=phone
                        end=Box::new(move || view! { <Show when=move || may.get()>{add()}</Show> }.into_any()) />
                }.into_any()
            }}
            {move || offline.get().then(|| offline_line(ui.lang.get(), loaded_at.get()))}
            {move || match state.get() {
                Load::Loading => Some(view! {
                    <div class="wm-loading">{(0..4).map(|_| view! { <SkeletonRow /> }).collect_view()}</div>
                }.into_any()),
                Load::Error(code) => Some(not_loaded(ui.lang.get(), "tm-error", code, on_retry)),
                Load::Ready(_) => None,
            }}
            <Show when=move || ready.get()>
                <p class="mw-line t-body">
                    {move || {
                        let name = team.with(|a| a.name.clone());
                        let key = if may.get() { "tm-lead-in" } else { "tm-lead-in-view" };
                        t(ui.lang.get(), key, Some(&with(&[("name", name)])))
                    }}
                </p>
                {move || look.not_done.get().map(|code| wrong(ui.lang.get(), code))}
                {list}
            </Show>
            {phone.then(|| view! { <Show when=move || may.get()><div class="at-foot">{add()}</div></Show> })}
            <MemberSheet team=team look=look on_save=on_save phone=phone />
            <RemoveSheet team=team look=look on_remove=on_remove />
        </div>
    }
}

fn wrong(lang: Lang, code: String) -> impl IntoView {
    view! {
        <p class="form-message form-message-error t-label-regular" role="alert">
            <IconView icon=Icon::Alert size=18 />
            <span>{t(lang, "tm-not-saved", Some(&with(&[("code", code)])))}</span>
        </p>
    }
}

/// Someone new, looked for first, or one of the team.
#[component]
fn MemberSheet(
    team: Memo<Team>,
    look: Look,
    on_save: Callback<Member>,
    phone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |key: &'static str| Signal::derive(move || t(ui.lang.get(), key, None));
    let title = Signal::derive(move || match look.who.get() {
        Some(m) => m.name,
        None => t(ui.lang.get(), "tm-add", None),
    });
    let nobody = Signal::derive(move || look.who.with(Option::is_none));
    let pick = Callback::new(move |p: FoundPerson| {
        // Already there: their own page opens instead of a second one.
        let known = team.with_untracked(|a| a.people.iter().find(|m| m.id == p.id).cloned());
        look.new.set(known.is_none());
        let empower = team.with_untracked(|a| a.may_empower);
        look.fill(Some(known.unwrap_or(Member {
            id: p.id,
            name: p.name,
            username: p.username,
            empower,
            ..Member::default()
        })));
    });
    let roles = Signal::derive(move || {
        let lang = ui.lang.get();
        let one = |value: &str, key: &str| SelectOption {
            value: value.into(),
            label: t(lang, key, None),
        };
        let mut all = vec![one("", "tm-no-part")];
        all.extend(ROLES.iter().map(|r| one(r, &format!("tm-{r}"))));
        all.push(one(OWN, "tm-own"));
        all
    });
    let groups = Signal::derive(move || {
        team.with(|a| {
            a.groups
                .iter()
                .map(|g| SelectOption {
                    value: g.id.clone(),
                    label: g.name.clone(),
                })
                .collect::<Vec<_>>()
        })
    });
    let sessions = Signal::derive(move || {
        let lang = ui.lang.get();
        team.with(|a| {
            a.sessions
                .iter()
                .enumerate()
                .map(|(i, s)| {
                    let n = t(
                        lang,
                        "dr-session",
                        Some(&with(&[("n", (i + 1).to_string())])),
                    );
                    SelectOption {
                        value: s.id.clone(),
                        label: match &s.title {
                            Some(title) => format!("{n}{}{title}", comma(lang)),
                            None => n,
                        },
                    }
                })
                .collect::<Vec<_>>()
        })
    });
    // Nothing picked is all of them, and the box says so.
    let all_if_none = move |picked: RwSignal<String>, key: &'static str| {
        Signal::derive(move || {
            picked
                .with(String::is_empty)
                .then(|| t(ui.lang.get(), key, None))
        })
    };
    let teaches = Memo::new(move |_| {
        look.role
            .with(|r| matches!(r.as_str(), "instructor" | "teacher"))
    });
    let empower = Memo::new(move |_| look.who.with(|w| w.as_ref().is_some_and(|m| m.empower)));
    let form = move || {
        view! {
            {move || look.failed.get().map(|code| wrong(ui.lang.get(), code))}
            <Select label=tr("tm-part") options=roles value=look.role />
            <Show when=move || look.role.with(|r| r == OWN)>
                <TextField label=tr("tm-own-words") value=look.own />
            </Show>
            <Show when=move || look.role.with(|r| r == "instructor") && groups.with(|g| !g.is_empty())>
                <Select label=tr("tm-groups") options=groups value=look.groups many=true
                    shown=all_if_none(look.groups, "tm-all-groups") />
            </Show>
            <Show when=move || teaches.get() && sessions.with(|s| s.len() > 1)>
                <Select label=tr("dr-sessions") options=sessions value=look.sessions many=true
                    shown=all_if_none(look.sessions, "tm-all-sessions") />
            </Show>
            <Show when=move || empower.get()>
                <div class="rs-hold">
                    <span class="row-text">
                        <span class="t-body">{tr("tm-lead")}</span>
                        <span class="row-caption t-label-regular">{tr("tm-lead-line")}</span>
                    </span>
                    <Switch on=look.lead label=tr("tm-lead") />
                </div>
                <Show when=move || !look.lead.get()>
                    <Powers all=Signal::derive(move || team.with(|a| a.powers.clone())) held=look.powers phone=phone />
                </Show>
            </Show>
            <Show when=move || !empower.get()>
                <p class="mw-line t-label-regular">{tr("tm-no-empower")}</p>
            </Show>
        }
    };
    view! {
        <Sheet open=look.open title=title form=true wide=true
            actions=Box::new(move || view! {
                <div class="close-actions">
                    <Show when=move || !look.new.get()>
                        <Button label=tr("tm-remove") kind=ButtonKind::Quiet disabled=look.busy
                            on_click=Callback::new(move |()| { look.open.set(false); look.removing.set(true); }) />
                    </Show>
                    <Show when=move || look.new.get()>
                        <Button label=tr("profile-cancel") kind=ButtonKind::Quiet disabled=look.busy
                            on_click=Callback::new(move |()| look.open.set(false)) />
                    </Show>
                    {move || {
                        let label = if look.new.get() { tr("tm-add-yes") } else { tr("profile-save") };
                        view! {
                            <Button label=label busy=look.busy disabled=nobody
                                on_click=Callback::new(move |()| if let Some(m) = look.said() { on_save.run(m) }) />
                        }
                    }}
                </div>
            }.into_any())>
            {move || if nobody.get() {
                view! {
                    <PersonSearch finder=look.finder label=tr("tm-who") help=tr("np-find-help")
                        free=false open=look.open on_pick=pick on_enter=Callback::new(|_| ()) />
                }.into_any()
            } else {
                form().into_any()
            }}
        </Sheet>
    }
}

/// View and edit of each power this workshop can give, as in Give a title (P0.34).
#[component]
fn Powers(
    #[prop(into)] all: Signal<Vec<TeamPower>>,
    held: RwSignal<BTreeMap<String, Parts>>,
    phone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let rows = move || {
        let lang = ui.lang.get();
        all.get()
            .into_iter()
            .map(|p| {
                let had = held.with_untracked(|h| h.get(&p.key).copied().unwrap_or_default());
                let (view, edit) = (RwSignal::new(had.view), RwSignal::new(had.edit));
                let key = p.key.clone();
                Effect::new(move |_| {
                    let now = Parts {
                        view: view.get(),
                        edit: edit.get(),
                    };
                    held.update(|h| {
                        if now.view || now.edit {
                            h.insert(key.clone(), now);
                        } else {
                            h.remove(&key);
                        }
                    });
                });
                let name = p.name.pick(lang.tag()).to_string();
                let a = with(&[("power", name.clone())]);
                view! {
                    <div class="give-power" role="row">
                        <span class="t-label" role="cell">{name}</span>
                        <span role="cell"><Checkbox checked=view label=Signal::stored(t(lang, "give-view-of", Some(&a))) /></span>
                        <span role="cell"><Checkbox checked=edit label=Signal::stored(t(lang, "give-edit-of", Some(&a))) /></span>
                    </div>
                }
            })
            .collect_view()
    };
    view! {
        <div class="give-powers tm-powers" class:tm-phone=phone role="table">
            <div class="give-power give-power-head t-caption" role="row">
                <span role="columnheader">{move || t(ui.lang.get(), "tm-powers", None)}</span>
                <span role="columnheader">{move || t(ui.lang.get(), "people-power-view", None)}</span>
                <span role="columnheader">{move || t(ui.lang.get(), "people-power-edit", None)}</span>
            </div>
            {rows}
        </div>
    }
}

/// 142:51548.
#[component]
fn RemoveSheet(team: Memo<Team>, look: Look, on_remove: Callback<String>) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |key: &'static str| Signal::derive(move || t(ui.lang.get(), key, None));
    let name = move || {
        look.who
            .with(|w| w.as_ref().map(|m| m.name.clone()).unwrap_or_default())
    };
    let title = Signal::derive(move || {
        t(
            ui.lang.get(),
            "tm-remove-ask",
            Some(&with(&[("name", name())])),
        )
    });
    let body = Signal::derive(move || {
        let lang = ui.lang.get();
        let about = team.with(|a| a.name.clone());
        let mentors = look
            .who
            .with(|w| w.as_ref().is_some_and(|m| !m.mentors.is_empty()));
        let key = if mentors {
            "tm-remove-mentor"
        } else {
            "tm-remove-body"
        };
        t(
            lang,
            key,
            Some(&with(&[("name", name()), ("workshop", about)])),
        )
    });
    view! {
        <Sheet open=look.removing title=title body=body form=true confirm_dialog=true actions_start=true
            actions=Box::new(move || view! {
                <Button label=tr("profile-cancel") kind=ButtonKind::Quiet disabled=look.busy
                    on_click=Callback::new(move |()| look.removing.set(false)) />
                <Button label=tr("tm-remove-yes") kind=ButtonKind::Destructive busy=look.busy
                    on_click=Callback::new(move |()| {
                        if let Some(m) = look.who.get_untracked() { on_remove.run(m.id) }
                    }) />
            }.into_any()) />
    }
}

#[cfg(debug_assertions)]
pub fn sample(lang: Lang) -> Team {
    use wameedh_supa::people::Names;
    use wameedh_supa::team::{Mentors, TeamGroup, TeamSession};
    let ar = lang == Lang::Ar;
    let group = |id: &str, en: &str, name: &str| TeamGroup {
        id: id.into(),
        name: if ar { name } else { en }.into(),
    };
    let power = |key: &str, en: &str, fr: &str, name: &str| TeamPower {
        key: key.into(),
        name: Names {
            en: en.into(),
            fr: fr.into(),
            ar: name.into(),
        },
    };
    let person = |id: &str, en: &str, name: &str, role: &str| Member {
        id: id.into(),
        name: if ar { name } else { en }.into(),
        role: Some(role.into()),
        empower: true,
        ..Member::default()
    };
    let edits = |keys: &[&str]| {
        keys.iter()
            .map(|k| {
                (
                    k.to_string(),
                    Parts {
                        view: true,
                        edit: true,
                    },
                )
            })
            .collect::<BTreeMap<_, _>>()
    };
    Team {
        id: "w".into(),
        name: if ar {
            "الأنظمة المدمجة"
        } else {
            "Embedded Systems"
        }
        .into(),
        may_edit: true,
        may_empower: true,
        groups: vec![group("a", "A", "أ"), group("b", "B", "ب")],
        sessions: ["s1", "s2", "s3"]
            .into_iter()
            .map(|id| TeamSession {
                id: id.into(),
                title: None,
            })
            .collect(),
        powers: vec![
            power("workshops", "Workshops", "Ateliers", "الورشات"),
            power(
                "messages",
                "Message participants",
                "Écrire aux participants",
                "مراسلة المشاركين",
            ),
            power("attendance", "Attendance", "Présences", "الحضور"),
        ],
        people: vec![
            Member {
                lead: true,
                groups: vec!["a".into()],
                mentors: vec![Mentors {
                    name: None,
                    n: 1,
                    grp: None,
                }],
                ..person("u1", "Lina Kaci", "لينا قاسي", "instructor")
            },
            Member {
                groups: vec!["b".into()],
                powers: edits(&["attendance", "messages"]),
                ..person("u2", "Ayoub Bensalem", "أيوب بن سالم", "instructor")
            },
            Member {
                powers: edits(&["workshops"]),
                ..person("u3", "Mahdi Haddad", "مهدي حداد", "organiser")
            },
            Member {
                sessions: vec!["s1".into(), "s3".into()],
                powers: edits(&["attendance"]),
                ..person("u4", "Dr. Samir Belaid", "د. سمير بلعيد", "teacher")
            },
        ],
    }
}

#[cfg(debug_assertions)]
#[component]
pub fn TeamPreview(state: String) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let look = Look::new();
    let mut team = sample(ui.lang.get_untracked());
    let first = team.people[0].clone();
    match state.as_str() {
        "add" | "notfound" => {
            look.add();
            if state == "notfound" {
                look.finder.words.set("nassim.b".into());
                look.finder.none.set(true);
            }
        }
        "person" => look.change(team.people[1].clone()),
        "own" => {
            let mut m = team.people[2].clone();
            m.role = Some("Photographer".into());
            look.change(m);
        }
        "leader" => look.change(first.clone()),
        "nopowers" => {
            let mut m = team.people[1].clone();
            m.empower = false;
            look.change(m);
        }
        "remove" => {
            look.change(first.clone());
            look.open.set(false);
            look.removing.set(true);
        }
        "notremoved" => look.not_done.set(Some("D-500".into())),
        "notsaved" => {
            look.change(team.people[1].clone());
            look.failed.set(Some("D-500".into()));
        }
        "empty" => team.people.clear(),
        "readonly" => team.may_edit = false,
        _ => {}
    }
    let k = state.clone();
    let now = Signal::derive(move || match k.as_str() {
        "loading" => Load::Loading,
        "error" => Load::Error("D-503".into()),
        _ => Load::Ready(team.clone()),
    });
    let offline = state == "offline";
    crate::screens::door::sample::framed("workshop-management", move |phone| {
        view! {
            <TeamPage state=now look=look offline=Signal::stored(offline)
                loaded_at=Signal::stored(Some("09:40".to_string())) phone=phone
                on_save=Callback::new(|_| ()) on_remove=Callback::new(|_| ())
                on_retry=Callback::new(|()| ()) on_back=Callback::new(|()| ()) />
        }
        .into_any()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain(s: String) -> String {
        s.replace(['\u{2068}', '\u{2069}'], "")
    }

    #[test]
    fn says_what_each_one_is() {
        let mut team = sample(Lang::En);
        team.people[0].mentors.clear();
        let said: Vec<String> = team
            .people
            .iter()
            .map(|m| plain(part(Lang::En, &team, m)))
            .collect();
        assert_eq!(
            said,
            [
                "Lead, instructor of group A",
                "Instructor of group B",
                "Organiser",
                "Teacher, sessions 1 and 3"
            ]
        );
    }

    #[test]
    fn says_what_each_one_may_do() {
        let mut team = sample(Lang::En);
        assert_eq!(
            may_do(Lang::En, &team, &team.people[0]).as_deref(),
            Some("All workshop powers")
        );
        assert_eq!(
            may_do(Lang::En, &team, &team.people[1]).as_deref(),
            Some("Message participants, Attendance")
        );
        if let Some(p) = team.people[3].powers.get_mut("attendance") {
            p.edit = false;
        }
        assert_eq!(
            may_do(Lang::En, &team, &team.people[3])
                .map(plain)
                .as_deref(),
            Some("Attendance (view only)")
        );
        team.people[3].powers.clear();
        assert_eq!(may_do(Lang::En, &team, &team.people[3]), None);
    }
}
