//! P4.08 What the check page shows (section 120:20758): for the whole workshop, then changed
//! for one person. On a PC the page it makes is beside it (120:20900).

use leptos::{html, prelude::*};
use wameedh_core::Lang;
use wameedh_supa::check_pages::{
    CheckParts, HandedIn, Own, Project, Setup, SetupOne, ShownFile, ShownTask, Whole,
};
use wameedh_supa::session_content::Attached;

use super::applications::message;
use super::certificate_design::said;
use super::certificate_person::{facts, member_rows};
use super::check_parts::{CheckPartsView, called, file_line};
use super::my_certificates::month;
use super::session_files::{ContentForm, Going, Row, is_github, link_name};
use super::task_words::named;
use crate::app::Ui;
use crate::controls::rich_dom::link_for;
use crate::controls::{
    Button, ButtonKind, Checkbox, ChoiceGroup, ChoiceOption, IconButton, ListCard, SkeletonRow,
    Switch, TextArea, TextField, sending as sending_words,
};
use crate::i18n::t;
use crate::icons::Icon;
use crate::shared::load::{Load, load_error};

pub const WHOLE: &str = "whole";
pub const ONE: &str = "one";

/// The two forms, and what they were read from.
#[derive(Clone, Copy)]
pub struct CheckSetup {
    pub state: RwSignal<Load<Setup>>,
    /// Which is shown: WHOLE or ONE.
    pub part: RwSignal<String>,
    pub covered: RwSignal<bool>,
    pub repo: RwSignal<bool>,
    pub text: RwSignal<String>,
    pub hand_ins: RwSignal<bool>,
    pub repos: RwSignal<bool>,
    pub files: ContentForm,
    pub tasks: RwSignal<Vec<String>>,
    pub own_text: RwSignal<String>,
    pub own_repo: RwSignal<String>,
    pub picked: RwSignal<Vec<String>>,
    pub own_files: ContentForm,
    /// The added files that are unticked: they go when it is saved.
    pub off: RwSignal<Vec<String>>,
    pub saving: RwSignal<bool>,
    /// Which part was saved.
    pub saved: RwSignal<Option<String>>,
    pub failed: RwSignal<Option<String>>,
}

/// What someone's part is while nothing of theirs was changed: the workshop's.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Usual {
    pub text: String,
    pub repo: String,
    pub picked: Vec<String>,
}

pub fn usual(s: &Setup, w: &Whole) -> Usual {
    let Some(one) = s.one.as_ref().filter(|o| o.side != "organiser") else {
        return Usual::default();
    };
    let project = s.tasks.iter().find(|t| t.project).map(|t| t.id.as_str());
    let of_project = |h: &&HandedIn| Some(h.task.as_str()) == project;
    let repo = one
        .sent
        .iter()
        .filter(of_project)
        .find(|h| is_repo(&h.of))
        .and_then(|h| h.of.link.clone())
        .filter(|_| w.repos);
    Usual {
        text: w.text.trim().to_string(),
        repo: repo.map(|r| short(&r)).unwrap_or_default(),
        picked: one
            .sent
            .iter()
            .filter(|h| {
                if of_project(h) {
                    w.hand_ins
                } else {
                    w.tasks.contains(&h.task)
                }
            })
            .filter_map(|h| h.of.file.clone())
            .collect(),
    }
}

/// "github.com/sara-mz/room-thermometer", as it is typed.
fn short(link: &str) -> String {
    format!("github.com/{}", link_name(link))
}

/// A repository, not only somebody's page on GitHub.
fn is_repo(f: &Attached) -> bool {
    is_github(f)
        && f.link
            .as_deref()
            .is_some_and(|l| link_name(l).contains('/'))
}

/// The address to keep of what was typed: empty for none, and an error for anything that
/// isn't a repository on GitHub.
pub fn repo_link(typed: &str) -> Result<String, ()> {
    let typed = typed.trim();
    if typed.is_empty() {
        return Ok(String::new());
    }
    let of = Attached {
        link: link_for(typed),
        ..Attached::default()
    };
    match of.link.as_deref().filter(|_| is_repo(&of)) {
        Some(l) => Ok(format!("https://{}", short(l))),
        None => Err(()),
    }
}

/// The page these make: what `app.check_page` gives once they are saved.
pub fn shown(s: &Setup, w: &Whole, own: &Own) -> CheckParts {
    let one = s.one.clone().unwrap_or_default();
    let attendee = one.side != "organiser";
    let usual = usual(s, w);
    let full = |x: String| Some(x.trim().to_string()).filter(|x| !x.is_empty());
    let project = s.tasks.iter().find(|t| t.project).map(|t| t.id.clone());
    let theirs = |h: &HandedIn| ShownFile {
        of: h.of.clone(),
        theirs: true,
    };
    let mut files: Vec<ShownFile> = one
        .sent
        .iter()
        .filter(|h| match (&h.of.file, &own.picked) {
            (None, _) => false,
            (Some(f), Some(p)) => p.contains(f),
            (Some(f), None) => usual.picked.contains(f) && Some(&h.task) == project.as_ref(),
        })
        .map(theirs)
        .collect();
    let added = |f: &Attached| ShownFile {
        of: f.clone(),
        theirs: false,
    };
    files.extend(own.files.iter().map(added));
    if attendee {
        files.extend(w.files.iter().map(added));
    }
    let tasks = s
        .tasks
        .iter()
        .filter(|t| attendee && own.picked.is_none() && !t.project && w.tasks.contains(&t.id))
        .map(|t| ShownTask {
            n: t.n,
            title: t.title.clone(),
            files: one
                .sent
                .iter()
                .filter(|h| h.task == t.id && h.of.file.is_some())
                .map(theirs)
                .collect(),
        })
        .filter(|t| !t.files.is_empty())
        .collect();
    let p = Project {
        text: full(own.text.clone().unwrap_or(usual.text)),
        repo: full(
            own.repo
                .clone()
                .unwrap_or_else(|| repo_link(&usual.repo).unwrap_or_default()),
        ),
        files,
    };
    CheckParts {
        covered: if w.covered {
            s.covered.clone()
        } else {
            Vec::new()
        },
        repo: s.repo.clone().filter(|_| w.repo),
        project: (p != Project::default()).then_some(p),
        tasks,
    }
}

/// What the person's part is called: "Sara's final project", or what the certificate is for.
pub fn part_name(lang: Lang, one: &SetupOne, of_workshop: bool) -> String {
    if of_workshop && one.side != "organiser" {
        return said(
            lang,
            "ckp-their-project",
            &[("name", called(&one.name, !one.members.is_empty()))],
        );
    }
    one.about.clone()
}

impl CheckSetup {
    pub fn new() -> Self {
        Self {
            state: RwSignal::new(Load::Loading),
            part: RwSignal::new(ONE.into()),
            covered: RwSignal::new(false),
            repo: RwSignal::new(false),
            text: RwSignal::new(String::new()),
            hand_ins: RwSignal::new(false),
            repos: RwSignal::new(false),
            files: ContentForm::new(),
            tasks: RwSignal::new(Vec::new()),
            own_text: RwSignal::new(String::new()),
            own_repo: RwSignal::new(String::new()),
            picked: RwSignal::new(Vec::new()),
            own_files: ContentForm::new(),
            off: RwSignal::new(Vec::new()),
            saving: RwSignal::new(false),
            saved: RwSignal::new(None),
            failed: RwSignal::new(None),
        }
    }

    pub fn setup(&self) -> Option<Setup> {
        self.state.with(|s| match s {
            Load::Ready(s) => Some(s.clone()),
            _ => None,
        })
    }

    pub fn show(&self, s: Setup) {
        let w = s.whole.clone().unwrap_or_default();
        let one = s.one.clone().unwrap_or_default();
        let usual = usual(&s, &w);
        self.covered.set(w.covered);
        self.repo.set(w.repo);
        self.text.set(w.text.clone());
        self.hand_ins.set(w.hand_ins);
        self.repos.set(w.repos);
        self.files.fill(None, Some(w.files));
        self.tasks.set(w.tasks);
        self.own_text.set(one.text.unwrap_or(usual.text));
        self.own_repo.set(match one.repo {
            Some(r) if r.is_empty() => r,
            Some(r) => short(&r),
            None => usual.repo,
        });
        self.picked.set(one.picked.unwrap_or(usual.picked));
        self.own_files.fill(None, Some(one.files));
        self.off.set(Vec::new());
        self.state.set(Load::Ready(s));
    }

    fn kept(&self, form: ContentForm) -> Vec<Attached> {
        let off = self.off.get();
        form.files
            .get()
            .into_iter()
            .filter(|r| r.going == Going::There)
            .map(|r| r.of)
            .filter(|f| f.file.as_ref().is_none_or(|f| !off.contains(f)))
            .collect()
    }

    pub fn whole(&self) -> Whole {
        Whole {
            covered: self.covered.get(),
            repo: self.repo.get(),
            text: self.text.get().trim().to_string(),
            hand_ins: self.hand_ins.get(),
            repos: self.repos.get(),
            files: self.kept(self.files),
            tasks: self.tasks.get(),
        }
    }

    /// One person's, only what isn't the workshop's. None: the repository isn't one.
    pub fn own(&self) -> Option<Own> {
        let s = self.setup()?;
        let usual = usual(&s, &self.whole());
        let text = self.own_text.get().trim().to_string();
        let repo = repo_link(&self.own_repo.get()).ok()?;
        let picked = self.picked.get();
        let same =
            picked.len() == usual.picked.len() && usual.picked.iter().all(|f| picked.contains(f));
        Some(Own {
            text: (text != usual.text).then_some(text),
            repo: (Ok(repo.clone()) != repo_link(&usual.repo)).then_some(repo),
            picked: (!same).then_some(picked),
            files: self.kept(self.own_files),
        })
    }

    /// The parts that were changed since they were read: the workshop's, the person's.
    pub fn changed(&self) -> (bool, bool) {
        let Some(s) = self.setup() else {
            return (false, false);
        };
        let whole = s.whole.as_ref().is_some_and(|w| {
            let now = self.whole();
            Whole {
                text: w.text.trim().to_string(),
                ..w.clone()
            } != now
        });
        let one = s.one.as_ref().is_some_and(|o| {
            self.own().is_none_or(|n| {
                (&n.text, &n.repo, &n.files) != (&o.text, &o.repo, &o.files)
                    || n.picked.is_some() != o.picked.is_some()
                    || n.picked
                        .as_ref()
                        .zip(o.picked.as_ref())
                        .is_some_and(|(a, b)| {
                            a.len() != b.len() || !a.iter().all(|f| b.contains(f))
                        })
            })
        });
        (whole, one)
    }
}

#[derive(Clone, Copy)]
pub struct Acts {
    pub on_save: Callback<()>,
    pub on_back: Callback<()>,
    pub on_retry: Callback<()>,
    /// Sends one for the whole workshop (true) or for the person: its row, and the file.
    pub on_file: Callback<(bool, u32, web_sys::File)>,
}

#[component]
pub fn CheckSetupPage(
    form: CheckSetup,
    acts: Acts,
    #[prop(into)] offline: Signal<bool>,
    phone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let setup = Memo::new(move |_| form.setup().unwrap_or_default());
    let may_edit = Memo::new(move |_| setup.with(|s| s.may_edit));
    let one = Memo::new(move |_| setup.with(|s| s.one.clone().unwrap_or_default()));
    let has_workshop = Memo::new(move |_| setup.with(|s| s.workshop.is_some()));
    let first = Signal::derive(move || one.with(|o| called(&o.name, !o.members.is_empty())));

    // Their part follows the workshop's as long as it says the same.
    Effect::new(move |was: Option<Usual>| {
        let s = setup.get();
        let now = usual(&s, &form.whole());
        if let Some(was) = was.filter(|w| *w != now) {
            untrack(|| {
                if form.own_text.with(|t| t.trim() == was.text) {
                    form.own_text.set(now.text.clone());
                }
                if form.own_repo.with(|r| *r == was.repo) {
                    form.own_repo.set(now.repo.clone());
                }
                if form.picked.with(|p| *p == was.picked) {
                    form.picked.set(now.picked.clone());
                }
            });
        }
        now
    });
    // Something else was changed: it isn't saved any more.
    Effect::new(move |_| {
        let (a, b) = form.changed();
        if (a || b) && form.saved.with_untracked(Option::is_some) {
            form.saved.set(None);
        }
    });

    let switch = move |key: &'static str, on: RwSignal<bool>| {
        view! {
            <div class="ckp-switch">
                <span class="t-body">{tr(key)}</span>
                <Switch on=on label=tr(key) disabled=Signal::derive(move || !may_edit.get()) />
            </div>
        }
    };
    // A file with a tick: what they handed in, or one that was added.
    let ticked = move |name: String,
                       line: String,
                       on: Signal<bool>,
                       set: Callback<bool>,
                       sending: bool| {
        let checked = RwSignal::new(on.get_untracked());
        Effect::new(move |_| checked.set(on.get()));
        Effect::new(move |was: Option<bool>| {
            let now = checked.get();
            if was.is_some_and(|w| w != now) && now != on.get_untracked() {
                set.run(now);
            }
            now
        });
        let label = name.clone();
        view! {
            <div class="row ckp-file">
                <Checkbox checked=checked label=Signal::derive(move || label.clone())
                    disabled=Signal::derive(move || sending || !may_edit.get()) />
                <span class="row-text">
                    <span class="row-title t-body" dir="auto">{name}</span>
                    {(!line.is_empty()).then(|| view! { <span class="row-caption t-label-regular">{line}</span> })}
                </span>
            </div>
        }
    };
    let added = move |r: Row, everyone: bool| {
        let lang = ui.lang.get();
        let name = r.of.name.clone().unwrap_or_default();
        let line = match r.going {
            Going::There if everyone => {
                let what = file_line(lang, &r.of, false);
                said(lang, "ckp-everyone", &[("what", what)])
            }
            Going::There => file_line(lang, &r.of, false),
            Going::Sending(n) => sending_words(lang, n),
            Going::NotSent => t(lang, "sf-row-not-sent", None),
        };
        let id = r.of.file.clone().unwrap_or_default();
        let of = id.clone();
        let on = Signal::derive(move || form.off.with(|o| !o.contains(&of)));
        let set = Callback::new(move |on: bool| {
            form.off.update(|o| {
                o.retain(|x| *x != id);
                if !on {
                    o.push(id.clone());
                }
            });
        });
        ticked(name, line, on, set, r.going != Going::There)
    };
    let add_file = move |everyone: bool| {
        let to = if everyone { form.files } else { form.own_files };
        let input = NodeRef::<html::Input>::new();
        let on_pick = move |_| {
            let Some(i) = input.get_untracked() else {
                return;
            };
            let file = i.files().and_then(|f| f.get(0));
            // The same file can be chosen again.
            i.set_value("");
            let Some(f) = file else { return };
            to.failed.set(None);
            // The row of one that didn't go is over.
            to.files.update(|v| v.retain(|r| r.going != Going::NotSent));
            let of = Attached {
                name: Some(f.name()),
                size: Some(f.size() as u64),
                mime: Some(f.type_()),
                ..Attached::default()
            };
            acts.on_file
                .run((everyone, to.add(of, Going::Sending(0)), f));
        };
        view! {
            {move || to.failed.get().map(|m| message("form-message-error", Icon::Alert, m))}
            {move || may_edit.get().then(|| view! {
                <input type="file" hidden node_ref=input on:change=on_pick />
                <div class="ckp-add">
                    <Button label=tr("ckp-add-file") kind=ButtonKind::Quiet
                        disabled=Signal::derive(move || offline.get() || to.files.with(|v| v.len() >= 50))
                        on_click=Callback::new(move |()| if let Some(i) = input.get_untracked() { i.click() }) />
                </div>
            })}
        }
    };

    let for_all = move || {
        let s = setup.get_untracked();
        let others = s
            .tasks
            .iter()
            .filter(|t| !t.project)
            .cloned()
            .collect::<Vec<_>>();
        let has_project = s.tasks.iter().any(|t| t.project);
        view! {
            {(!s.covered.is_empty()).then(|| switch("ckp-covered", form.covered))}
            {s.repo.is_some().then(|| switch("ckp-github", form.repo))}
            <h2 class="t-headline ckp-part">{tr("ckp-project")}</h2>
            <TextArea label=tr("ckp-text-all") value=form.text disabled=Signal::derive(move || !may_edit.get()) />
            {has_project.then(|| view! {
                {switch("ckp-hand-ins", form.hand_ins)}
                {switch("ckp-repos", form.repos)}
            })}
            {move || {
                let rows = form.files.files.get();
                (!rows.is_empty()).then(|| view! {
                    <ListCard>{rows.into_iter().map(|r| added(r, true)).collect_view()}</ListCard>
                })
            }}
            {add_file(true)}
            {(!others.is_empty()).then(|| view! {
                <h2 class="t-headline ckp-part">{tr("ckp-tasks")}</h2>
                {others.into_iter().map(|k| {
                    let on = RwSignal::new(form.tasks.with_untracked(|v| v.contains(&k.id)));
                    let id = k.id.clone();
                    Effect::new(move |was: Option<bool>| {
                        let now = on.get();
                        if was.is_some_and(|w| w != now) {
                            form.tasks.update(|v| {
                                v.retain(|x| *x != id);
                                if now {
                                    v.push(id.clone());
                                }
                            });
                        }
                        now
                    });
                    let name = Signal::derive(move || named(ui.lang.get(), k.n, &k.title));
                    view! {
                        <div class="ckp-switch">
                            <span class="t-body" dir="auto">{name}</span>
                            <Switch on=on label=name disabled=Signal::derive(move || !may_edit.get()) />
                        </div>
                    }
                }).collect_view()}
            })}
        }
    };
    let repo_wrong = Signal::derive(move || {
        repo_link(&form.own_repo.get())
            .is_err()
            .then(|| t(ui.lang.get(), "ckp-repo-wrong", None))
    });
    let for_one = move || {
        let sent = one
            .get_untracked()
            .sent
            .into_iter()
            .filter(|h| h.of.file.is_some())
            .collect::<Vec<_>>();
        view! {
            <h2 class="t-headline ckp-part" dir="auto">
                {move || one.with(|o| part_name(ui.lang.get(), o, has_workshop.get()))}
            </h2>
            <TextArea label=tr("ckp-text") value=form.own_text disabled=Signal::derive(move || !may_edit.get()) />
            {move || {
                let lang = ui.lang.get();
                let rows = form.own_files.files.get();
                let sent = sent.clone();
                (!rows.is_empty() || !sent.is_empty()).then(|| view! {
                    <ListCard>
                        {sent.into_iter().map(|h| {
                            let id = h.of.file.clone().unwrap_or_default();
                            let of = id.clone();
                            let on = Signal::derive(move || form.picked.with(|p| p.contains(&of)));
                            let set = Callback::new(move |on: bool| form.picked.update(|p| {
                                p.retain(|x| *x != id);
                                if on {
                                    p.push(id.clone());
                                }
                            }));
                            let line = file_line(lang, &h.of, true);
                            ticked(h.of.name.clone().unwrap_or_default(), line, on, set, false)
                        }).collect_view()}
                        {rows.into_iter().map(|r| added(r, false)).collect_view()}
                    </ListCard>
                })
            }}
            {add_file(false)}
            <TextField label=tr("ckp-repo") value=form.own_repo helper=tr("ckp-hide") error=repo_wrong
                disabled=Signal::derive(move || !may_edit.get()) inputmode="url" autocomplete="off" />
        }
    };

    let told = move || {
        let lang = ui.lang.get();
        let saved = form.saved.get().map(|part| {
            let line = if part == WHOLE {
                t(lang, "ckp-saved-all", None)
            } else {
                said(lang, "ckp-saved", &[("name", first.get())])
            };
            message("form-message-success", Icon::Check, line)
        });
        let failed = form.failed.get().map(|code| {
            message(
                "form-message-error",
                Icon::Alert,
                said(lang, "ce-not-saved", &[("code", code)]),
            )
        });
        view! { {saved}{failed} }
    };
    let tabs = Signal::derive(move || {
        let lang = ui.lang.get();
        vec![
            ChoiceOption {
                value: WHOLE.into(),
                label: t(lang, "ckp-whole", None),
            },
            ChoiceOption {
                value: ONE.into(),
                label: said(lang, "ckp-only", &[("name", first.get())]),
            },
        ]
    });
    let sending = move || form.files.is_sending() || form.own_files.is_sending();
    let save = move || {
        view! {
            <Button label=tr("cd-save") busy=form.saving
                disabled=Signal::derive(move || {
                    offline.get() || form.changed() == (false, false) || sending() || repo_wrong.with(Option::is_some)
                })
                on_click=acts.on_save />
        }
    };
    let fields = move || {
        view! {
            {move || has_workshop.get().then(|| view! {
                <div class="ckp-tabs"><ChoiceGroup label=tr("ckp-title") options=tabs value=form.part /></div>
            })}
            <p class="ckp-always t-body">
                {move || t(ui.lang.get(), if one.with(|o| !o.members.is_empty()) { "ckp-always-team" } else if has_workshop.get() { "ckp-always" } else { "ckp-always-own" }, None)}
            </p>
            {move || if has_workshop.get() && form.part.with(|p| p == WHOLE) {
                for_all().into_any()
            } else {
                for_one().into_any()
            }}
        }
    };
    let preview = move || {
        let lang = ui.lang.get();
        let o = one.get();
        let of_workshop = has_workshop.get();
        let own = form.own().unwrap_or_default();
        let parts = setup.with(|s| shown(s, &form.whole(), &own));
        let rows = [
            ("cc-student-id", o.student_id.clone().unwrap_or_default()),
            (
                "chk-workshop",
                if of_workshop {
                    o.about.clone()
                } else {
                    String::new()
                },
            ),
            ("chk-issued", month(lang, &o.month)),
        ];
        let rows = rows
            .into_iter()
            .filter(|(_, v)| !v.is_empty())
            .map(|(k, v)| (t(lang, k, None), v))
            .collect();
        view! {
            <p class="ckp-preview t-label-regular">{t(lang, "ckp-preview", None)}</p>
            <h2 class="t-large-title" dir="auto">{o.name.clone()}</h2>
            {facts(rows)}
            {(!o.members.is_empty()).then(|| view! {
                <h3 class="t-headline">{t(lang, "ca-members", None)}</h3>
                {facts(member_rows(&o.members))}
            })}
            <CheckPartsView parts=parts project=part_name(lang, &o, of_workshop) alone=!of_workshop />
        }
    };
    let stage = Memo::new(move |_| {
        form.state.with(|s| match s {
            Load::Loading => String::new(),
            Load::Error(c) => c.clone(),
            Load::Ready(_) => "ready".into(),
        })
    });
    let body = move || match stage.get().as_str() {
        "" => view! { <div aria-busy="true"><SkeletonRow /><SkeletonRow /><SkeletonRow /></div> }
            .into_any(),
        "ready" => fields().into_any(),
        code => load_error(
            ui.lang.get_untracked(),
            "ckp-error",
            code.to_string(),
            acts.on_retry,
        ),
    };
    let edits = Memo::new(move |_| stage.with(|s| s == "ready") && may_edit.get());
    if phone {
        return view! {
            <div class="cd cd-phone ckp">
                <div class="cd-main">
                    <nav class="auth-nav give-nav"><IconButton icon=Icon::Back label=tr("go-back") on_click=acts.on_back /></nav>
                    <h1 class="t-large-title">{tr("ckp-title")}</h1>
                    {told}
                    {body}
                    {move || edits.get().then(|| view! { <div class="ct-form-bar">{save()}</div> })}
                </div>
            </div>
        }
        .into_any();
    }
    view! {
        <div class="cd ckp">
            <div class="cd-main">
                <div class="cd-head">
                    <IconButton icon=Icon::Back label=tr("go-back") on_click=acts.on_back />
                    <h1 class="t-large-title">{tr("ckp-title")}</h1>
                </div>
                {told}
                {body}
                {move || edits.get().then(|| view! { <div class="ckp-save">{save()}</div> })}
            </div>
            {move || stage.with(|s| s == "ready").then(|| view! { <aside class="ckp-side">{preview}</aside> })}
        </div>
    }
    .into_any()
}

/// `#ckp-*`: Figma's Sara (120:20759, 120:20833, 120:20900) and what she handed in.
#[cfg(debug_assertions)]
#[component]
pub fn Preview(state: String) -> impl IntoView {
    use wameedh_supa::check_pages::{SetupTask, SetupWorkshop};
    let file = |id: &str, name: &str, size: Option<u64>, pages: Option<u32>| Attached {
        file: Some(id.into()),
        name: Some(name.into()),
        size,
        pages,
        ..Attached::default()
    };
    let sent = |of: Attached| HandedIn {
        of,
        task: "p".into(),
    };
    let task = |id: &str, n: u32, title: &str, project: bool| SetupTask {
        id: id.into(),
        n: Some(n),
        title: title.into(),
        project,
    };
    let own = state == "own";
    let s = Setup {
        may_edit: state != "readonly",
        workshop: (!own).then(|| SetupWorkshop {
            id: "w".into(),
            name: "Embedded Systems".into(),
        }),
        covered: vec![
            "Blink: GPIO and clocks".into(),
            "I2C and a temperature sensor".into(),
            "A small project".into(),
        ],
        repo: Some("https://github.com/wameedh/embedded-systems".into()),
        whole: (!own).then(|| Whole {
            covered: state.starts_with("all"),
            repo: state.starts_with("all"),
            text: "Each person’s final project for Embedded Systems".into(),
            hand_ins: true,
            repos: true,
            files: if state.starts_with("all") {
                vec![file("r", "README.pdf", None, Some(1))]
            } else {
                Vec::new()
            },
            tasks: Vec::new(),
        }),
        tasks: vec![
            task("a", 1, "Blink", false),
            task("b", 3, "Read the TMP102", false),
            task("p", 4, "Final project", true),
        ],
        one: Some(SetupOne {
            id: "c".into(),
            name: "Sara Meziane".into(),
            side: "attendee".into(),
            about: if own {
                "Placed second at the National Arduino Challenge, Oran".into()
            } else {
                "Embedded Systems".into()
            },
            month: "2026-12".into(),
            student_id: Some("202431211509".into()),
            members: Vec::new(),
            text: Some("Room thermometer: the temperature on an LCD, logged every minute".into()),
            repo: Some("https://github.com/sara-mz/room-thermometer".into()),
            picked: Some(vec!["m".into(), "t".into()]),
            files: Vec::new(),
            sent: if own {
                Vec::new()
            } else {
                vec![
                    sent(file("m", "main.c", Some(6_000), None)),
                    sent(file("t", "thermometer.jpg", Some(900_000), None)),
                    sent(file("d", "draft-v1.c", Some(3_000), None)),
                ]
            },
        }),
    };
    let form = CheckSetup::new();
    match state.as_str() {
        "loading" => {}
        "error" => form.state.set(Load::Error("D-503".into())),
        _ => form.show(s),
    }
    if state.starts_with("all") {
        form.part.set(WHOLE.into());
    }
    match state.as_str() {
        "saving" => {
            form.own_text.set("Room thermometer".into());
            form.saving.set(true);
        }
        "saved" => form.saved.set(Some(ONE.into())),
        "allsaved" => form.saved.set(Some(WHOLE.into())),
        "notsaved" => {
            form.own_text.set("Room thermometer".into());
            form.failed.set(Some("D-500".into()));
        }
        "wrongrepo" => form.own_repo.set("sara-mz".into()),
        "sending" => {
            form.own_files.add(
                file("x", "README.pdf", Some(40_000), None),
                Going::Sending(40),
            );
        }
        _ => {}
    }
    let nothing = Callback::new(|()| ());
    let acts = Acts {
        on_save: nothing,
        on_back: nothing,
        on_retry: nothing,
        on_file: Callback::new(|_| ()),
    };
    let offline = state == "offline";
    super::door::sample::framed("workshop-management", move |phone| {
        view! { <CheckSetupPage form=form acts=acts offline=Signal::stored(offline) phone=phone /> }
            .into_any()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use wameedh_supa::check_pages::SetupTask;

    fn sent(id: &str, task: &str) -> HandedIn {
        HandedIn {
            of: Attached {
                file: Some(id.into()),
                name: Some(format!("{id}.c")),
                ..Attached::default()
            },
            task: task.into(),
        }
    }

    fn setup() -> Setup {
        Setup {
            tasks: vec![
                SetupTask {
                    id: "blink".into(),
                    title: "Blink".into(),
                    ..SetupTask::default()
                },
                SetupTask {
                    id: "end".into(),
                    project: true,
                    ..SetupTask::default()
                },
            ],
            one: Some(SetupOne {
                side: "attendee".into(),
                sent: vec![
                    sent("a", "blink"),
                    sent("b", "end"),
                    HandedIn {
                        of: Attached {
                            link: Some("https://github.com/amina-bk/alert-system".into()),
                            ..Attached::default()
                        },
                        task: "end".into(),
                    },
                ],
                ..SetupOne::default()
            }),
            ..Setup::default()
        }
    }

    fn whole() -> Whole {
        Whole {
            text: "For all".into(),
            hand_ins: true,
            repos: true,
            tasks: vec!["blink".into()],
            ..Whole::default()
        }
    }

    #[test]
    fn a_person_with_nothing_of_their_own_follows_the_workshop() {
        let p = shown(&setup(), &whole(), &Own::default());
        let project = p.project.unwrap();
        assert_eq!(project.text.as_deref(), Some("For all"));
        assert_eq!(
            project.repo.as_deref(),
            Some("https://github.com/amina-bk/alert-system")
        );
        assert_eq!(project.files.len(), 1);
        assert_eq!(p.tasks[0].files[0].of.name.as_deref(), Some("a.c"));
    }

    #[test]
    fn what_is_picked_for_one_person_is_all_there_is() {
        let own = Own {
            text: Some(String::new()),
            repo: Some(String::new()),
            picked: Some(vec!["a".into()]),
            files: Vec::new(),
        };
        let p = shown(&setup(), &whole(), &own);
        let project = p.project.unwrap();
        assert_eq!((project.text, project.repo), (None, None));
        assert_eq!(project.files[0].of.name.as_deref(), Some("a.c"));
        assert!(p.tasks.is_empty());
    }

    #[test]
    fn an_organiser_has_no_project_of_the_workshops() {
        let mut s = setup();
        s.one.as_mut().unwrap().side = "organiser".into();
        assert!(shown(&s, &whole(), &Own::default()).is_empty());
    }

    #[test]
    fn a_repository_is_one_on_github() {
        let kept = "https://github.com/sara-mz/room-thermometer";
        assert_eq!(
            repo_link("github.com/sara-mz/room-thermometer").as_deref(),
            Ok(kept)
        );
        assert_eq!(repo_link(&format!("{kept}/tree/main")).as_deref(), Ok(kept));
        assert_eq!(repo_link("  ").as_deref(), Ok(""));
        assert!(repo_link("github.com/sara-mz").is_err());
        assert!(repo_link("example.com/a/b").is_err());
    }
}
