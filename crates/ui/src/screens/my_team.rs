//! P3.06 My team, for its mentor (99:2178): the job and its files, the tasks made for the
//! team, how each person does, and the sign-off for the certificates. An instructor's group
//! shows the same without the job. Also one person's tasks, and the job's editor.

use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::learning::TeamWords;
use wameedh_supa::workshop_tasks::{Follows, MyPeople, PersonWork};

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, IconButton, ListCard, ListRow, RichText, RowEnd, SectionHeader, StateBlock,
    TextField,
};
use crate::i18n::t;
use crate::icons::Icon;
use crate::screens::contacts::not_loaded;
use crate::screens::hand_ins::Email;
use crate::screens::learning::{Page, failed_note, offline_note, skeleton};
use crate::screens::session_files::{AttachFiles, ContentForm};
use crate::screens::task_words::{
    day, follows, group_named, listed, moment, n_of, named, say, sentences, standing_of, team_name,
};
use crate::screens::unlock::first_name;
use crate::screens::workshop_task_files::{FileRows, Opens, Words};
use crate::shared::leaving::{LeaveQuestion, Leaving};
use crate::shared::load::Load;
use crate::shared::names::PersonName;

/// Signing people off, which waits for its Undo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Signing {
    /// "Team 4", or a person's name.
    pub name: String,
    pub people: Vec<String>,
}

/// The team's job as it is written.
#[derive(Clone, Copy)]
pub struct JobForm {
    pub open: RwSignal<bool>,
    pub team: RwSignal<TeamWords>,
    pub title: RwSignal<String>,
    pub content: ContentForm,
    pub was: RwSignal<(
        String,
        Vec<wameedh_supa::text::Block>,
        Vec<wameedh_supa::session_content::Attached>,
    )>,
    pub saving: RwSignal<bool>,
    pub failed: RwSignal<Option<String>>,
    pub tried: RwSignal<bool>,
}

impl JobForm {
    pub fn new() -> Self {
        Self {
            open: RwSignal::new(false),
            team: RwSignal::new(TeamWords::default()),
            title: RwSignal::new(String::new()),
            content: ContentForm::new(),
            was: RwSignal::new(Default::default()),
            saving: RwSignal::new(false),
            failed: RwSignal::new(None),
            tried: RwSignal::new(false),
        }
    }

    pub fn fill(&self, p: &MyPeople) {
        let team = p.team.clone().unwrap_or_default();
        self.title.set(team.job.clone().unwrap_or_default());
        self.team.set(team);
        self.content
            .fill(Some(p.body.clone()), Some(p.files.clone()));
        self.content.limits.set(p.limits);
        self.saving.set(false);
        self.failed.set(None);
        self.tried.set(false);
        self.was.set(self.now());
    }

    fn now(
        &self,
    ) -> (
        String,
        Vec<wameedh_supa::text::Block>,
        Vec<wameedh_supa::session_content::Attached>,
    ) {
        self.content.body.track();
        self.content.files.track();
        (
            self.title.with(|x| x.trim().to_string()),
            // A text from a newer app isn't replaced by this one's.
            self.content
                .text()
                .unwrap_or_else(|| self.was.with_untracked(|w| w.1.clone())),
            self.content.attached(),
        )
    }

    /// What to save, or nothing without a title.
    pub fn job(
        &self,
    ) -> Option<(
        String,
        Vec<wameedh_supa::text::Block>,
        Vec<wameedh_supa::session_content::Attached>,
    )> {
        let job = untrack(|| self.now());
        (!job.0.is_empty()).then_some(job)
    }

    pub fn changed(self) -> Signal<bool> {
        Signal::derive(move || self.was.with(|w| *w != self.now()) || self.content.is_sending())
    }
}

impl Default for JobForm {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Copy)]
pub struct TeamActs {
    pub person: Callback<String>,
    /// A task's hand-ins; one of them for who hands it in.
    pub hand_ins: Callback<String>,
    pub hand_in: Callback<(String, String)>,
    pub new_task: Callback<()>,
    pub edit_job: Callback<()>,
    pub sign: Callback<Signing>,
    pub undo: Callback<()>,
    /// Takes one person's sign-off back.
    pub unsign: Callback<String>,
    pub email: Email,
    pub open: Opens,
    pub retry: Callback<()>,
    pub back: Callback<()>,
    /// The job's editor.
    pub attach: Callback<(u32, web_sys::File)>,
    pub save_job: Callback<()>,
}

fn undo_bar(lang: Lang, s: &Signing, undo: Callback<()>) -> impl IntoView + use<> {
    let said = say(lang, "mt-signed", [("name", s.name.clone())]);
    view! {
        <div class="gr-undo mt-undo t-label-regular" role="status">
            <span>{said}</span>
            <Button label=t(lang, "past-undo", None) kind=ButtonKind::Quiet on_click=undo />
        </div>
    }
}

/// Whether they are signed off, or are being signed off now.
fn is_signed(f: &Follows, signing: Option<&Signing>) -> bool {
    f.signed_at.is_some() || signing.is_some_and(|s| s.people.contains(&f.id))
}

#[component]
pub fn MyTeamView(
    #[prop(into)] state: Signal<Load<MyPeople>>,
    #[prop(into)] signing: Signal<Option<Signing>>,
    #[prop(into)] failed: Signal<Option<String>>,
    acts: TeamActs,
    #[prop(into)] offline: Signal<bool>,
    phone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let has_team =
        Memo::new(move |_| state.with(|s| matches!(s, Load::Ready(p) if p.team.is_some())));
    let pencil = move || {
        has_team.get().then(|| view! {
            <IconButton icon=Icon::Edit label=tr("mt-edit") disabled=offline on_click=acts.edit_job />
        })
    };
    let body = move || {
        let lang = ui.lang.get();
        let p = match state.get() {
            Load::Loading => return skeleton(6).into_any(),
            Load::Error(code) => return not_loaded(lang, "ls-team-error", code, acts.retry),
            Load::Ready(p) => p,
        };
        if p.team.is_none() && p.grp.is_none() {
            return view! {
                <h1 class="t-large-title">{t(lang, "mw-my-team", None)}</h1>
                <StateBlock icon=Icon::Workshop title=t(lang, "mt-none", None) body=t(lang, "mt-none-body", None) />
            }
            .into_any();
        }
        let group = p.grp.clone();
        let called = match (&p.team, &group) {
            (Some(m), _) => team_name(lang, m),
            (_, Some(g)) => group_named(lang, &g.name),
            _ => String::new(),
        };
        let head = match &p.team {
            Some(m) => {
                let grp = m.grp.as_ref();
                let grp = grp.map(|g| say(lang, "gr-group-in", [("name", g.clone())]));
                let line = listed(lang, [called.clone()].into_iter().chain(grp));
                match &m.job {
                    Some(job) => view! {
                        <p class="t-label ls-line">{line}</p>
                        <h1 class="t-large-title" dir="auto">{job.clone()}</h1>
                        <Words blocks=p.body.clone() files=None />
                    }
                    .into_any(),
                    None => view! {
                        <h1 class="t-large-title" dir="auto">{line}</h1>
                        <p class="t-body ls-line">{t(lang, "mt-no-job", None)}</p>
                    }
                    .into_any(),
                }
            }
            None => view! { <h1 class="t-large-title" dir="auto">{called.clone()}</h1> }.into_any(),
        };
        let files = p.team.is_some().then(|| {
            view! {
                <SectionHeader title=t(lang, "ls-team-files", None) action=tr("mt-add") on_action=acts.edit_job />
                <FileRows files=p.files.clone() on_open=acts.open />
            }
        });
        let tasks_title = if group.is_some() {
            "mt-group-tasks"
        } else {
            "mt-team-tasks"
        };
        let tasks = p
            .tasks
            .iter()
            .map(|x| {
                let l = &x.line;
                let id = l.id.clone();
                let when = l
                    .due
                    .as_deref()
                    .map(|at| say(lang, "ls-due", [("when", day(lang, at))]));
                let many =
                    (x.handed > 0 && x.of > 1).then(|| n_of(lang, "hi-n-of", x.handed, x.of));
                let one = (x.handed > 0 && x.of == 1).then(|| standing_of(lang, l));
                let line = sentences(when.into_iter().chain(many).chain(one));
                view! {
                    <ListRow title=named(lang, l.n, &l.title) caption=line end=RowEnd::Chevron
                        on_click=Callback::new(move |()| acts.hand_ins.run(id.clone())) />
                }
            })
            .collect_view();
        let none = p.tasks.is_empty();
        let people = p.people.clone();
        let all = people.clone();
        let rows = move || {
            let signing = signing.get();
            people
                .iter()
                .map(|f| {
                    let id = f.id.clone();
                    let signed =
                        is_signed(f, signing.as_ref()).then(|| t(lang, "mt-signed-off", None));
                    let how = Some(follows(lang, f.did, f.tasks, &f.missed)).filter(|s| !s.is_empty());
                    let line = sentences(how.into_iter().chain(signed));
                    let go = Callback::new(move |()| acts.person.run(id.clone()));
                    if line.is_empty() {
                        view! { <ListRow title=f.name.clone() end=RowEnd::Chevron on_click=go /> }.into_any()
                    } else {
                        view! { <ListRow title=f.name.clone() caption=line end=RowEnd::Chevron on_click=go /> }
                            .into_any()
                    }
                })
                .collect_view()
        };
        let sign = {
            let (all, called) = (all.clone(), called.clone());
            let is_group = group.is_some();
            move || {
                let lang = ui.lang.get();
                let signing = signing.get();
                let left: Vec<String> = all
                    .iter()
                    .filter(|f| !is_signed(f, signing.as_ref()))
                    .map(|f| f.id.clone())
                    .collect();
                if left.is_empty() {
                    let last = all.iter().filter_map(|f| {
                        let at = f.signed_at.clone()?;
                        Some((at, f.signed_by.clone()))
                    });
                    let by = last.max().and_then(|(at, by)| {
                        Some(say(
                            lang,
                            "mt-by",
                            [("name", by?), ("when", moment(lang, &at))],
                        ))
                    });
                    return match by {
                        Some(by) => {
                            view! { <ListRow title=t(lang, "mt-signed-off", None) caption=by end=RowEnd::Nothing /> }
                                .into_any()
                        }
                        None => view! { <ListRow title=t(lang, "mt-signed-off", None) end=RowEnd::Nothing /> }.into_any(),
                    };
                }
                let name = called.clone();
                let key = if is_group {
                    "mt-sign-group"
                } else {
                    "mt-sign-team"
                };
                let go = Callback::new(move |()| {
                    if !offline.get_untracked() {
                        acts.sign.run(Signing {
                            name: name.clone(),
                            people: left.clone(),
                        });
                    }
                });
                view! { <ListRow title=t(lang, key, None) caption=t(lang, "mt-for", None) end=RowEnd::Chevron on_click=go /> }
                    .into_any()
            }
        };
        let mail: Vec<(String, String)> =
            all.iter().map(|f| (f.id.clone(), f.name.clone())).collect();
        let nobody = mail.is_empty();
        let email = {
            let said = called.clone();
            Callback::new(move |()| acts.email.run((mail.clone(), said.clone())))
        };
        let key = if group.is_some() {
            "mt-email-group"
        } else {
            "mt-email-team"
        };
        view! {
            {move || offline.get().then(|| offline_note(t(ui.lang.get(), "mt-offline", None)))}
            {head}
            {files}
            <SectionHeader title=t(lang, tasks_title, None) action=tr("te-new") on_action=acts.new_task />
            {(!none).then(|| view! { <ListCard>{tasks}</ListCard> })}
            <SectionHeader title=t(lang, "mt-people", None) />
            {if nobody {
                view! { <p class="t-body ls-line">{t(lang, "mt-nobody", None)}</p> }.into_any()
            } else {
                view! {
                    <ListCard>{rows}</ListCard>
                    <ListCard>{sign}</ListCard>
                }.into_any()
            }}
            {move || failed.get().map(failed_note)}
            {move || signing.get().map(|s| undo_bar(ui.lang.get(), &s, acts.undo))}
            <div class="hi-foot hi-foot-wide" class:at-foot=phone>
                {(!phone).then_some(pencil)}
                <Button label=t(lang, key, None) kind=ButtonKind::Secondary
                    disabled=Signal::derive(move || nobody || offline.get()) on_click=email />
            </div>
        }
        .into_any()
    };
    view! { <Page phone=phone on_back=acts.back end=Some(view! { {pencil} }.into_any())>{body}</Page> }
}

/// One of them: their tasks, and the sign-off.
#[component]
pub fn PersonView(
    #[prop(into)] state: Signal<Load<PersonWork>>,
    #[prop(into)] signing: Signal<Option<Signing>>,
    #[prop(into)] failed: Signal<Option<String>>,
    acts: TeamActs,
    #[prop(into)] offline: Signal<bool>,
    phone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let body = move || {
        let lang = ui.lang.get();
        let p = match state.get() {
            Load::Loading => return skeleton(4).into_any(),
            Load::Error(code) => return not_loaded(lang, "mt-person-error", code, acts.retry),
            Load::Ready(p) => p,
        };
        let place = match (&p.team, &p.grp) {
            (Some(m), _) => Some(team_name(lang, m)),
            (None, Some(g)) => Some(group_named(lang, g)),
            _ => None,
        };
        let how = Some(follows(lang, p.did, p.tasks_n, &p.missed)).filter(|s| !s.is_empty());
        let rows = p
            .tasks
            .iter()
            .map(|x| {
                let to = (x.line.id.clone(), x.who.clone());
                view! {
                    <ListRow title=named(lang, x.line.n, &x.line.title) caption=standing_of(lang, &x.line)
                        end=RowEnd::Chevron on_click=Callback::new(move |()| acts.hand_in.run(to.clone())) />
                }
            })
            .collect_view();
        let any = !p.tasks.is_empty();
        let id = StoredValue::new(p.id.clone());
        let mine = move || signing.get().filter(|s| s.people.contains(&id.get_value()));
        let was = p.signed_at.clone().zip(p.signed_by.clone());
        let line = was.map(|(at, by)| {
            say(
                lang,
                "mt-signed-by",
                [("name", by), ("when", moment(lang, &at))],
            )
        });
        let signed = p.signed_at.is_some();
        let person = StoredValue::new(p.person.clone());
        let sign = say(lang, "mt-sign", [("name", first_name(&p.person))]);
        let acts_view = move || {
            let now = mine();
            if now.is_some() || signed {
                let back = Callback::new(move |()| {
                    if mine().is_some() {
                        acts.undo.run(());
                    } else {
                        acts.unsign.run(id.get_value());
                    }
                });
                return view! { <Button label=tr("mt-take-back") kind=ButtonKind::Secondary disabled=offline on_click=back /> }
                    .into_any();
            }
            let go = Callback::new(move |()| {
                acts.sign.run(Signing {
                    name: person.get_value(),
                    people: vec![id.get_value()],
                });
            });
            view! { <Button label=sign.clone() disabled=offline on_click=go /> }.into_any()
        };
        view! {
            {move || failed.get().map(failed_note)}
            {move || offline.get().then(|| offline_note(t(ui.lang.get(), "mt-offline", None)))}
            <h1 class="t-large-title" dir="auto"><PersonName id=p.id.clone() name=p.person.clone() /></h1>
            <p class="t-body ls-line">{sentences(place.into_iter().chain(how))}</p>
            {any.then(|| view! { <ListCard>{rows}</ListCard> })}
            {line.map(|l| view! { <p class="t-body ls-line">{l}</p> })}
            {move || mine().map(|s| undo_bar(ui.lang.get(), &s, acts.undo))}
            <div class="hi-foot hi-foot-last" class:at-foot=phone>
                <Button label=tr("hi-email") kind=ButtonKind::Secondary disabled=offline
                    on_click=Callback::new(move |()| acts.email.run((vec![(id.get_value(), person.get_value())], String::new()))) />
                {acts_view}
            </div>
        }
        .into_any()
    };
    view! { <Page phone=phone on_back=acts.back>{body}</Page> }
}

/// "Team 4's job".
#[component]
pub fn JobEditor(
    form: JobForm,
    acts: TeamActs,
    leaving: Leaving,
    #[prop(into)] offline: Signal<bool>,
    phone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let title = Signal::derive(move || {
        let lang = ui.lang.get();
        let name = form.team.with(|m| team_name(lang, m));
        say(lang, "mt-job", [("name", name)])
    });
    let error = Signal::derive(move || {
        (form.tried.get() && form.title.with(|x| x.trim().is_empty()))
            .then(|| t(ui.lang.get(), "mt-no-title", None))
    });
    let waits = Signal::derive(move || {
        offline.get() || form.content.files.with(|_| form.content.is_sending())
    });
    let lost = Signal::derive(move || say(ui.lang.get(), "te-leave-body", [("task", title.get())]));
    view! {
        <Page phone=phone on_back=leaving.close()>
            {move || form.failed.get().map(failed_note)}
            <h1 class="t-large-title" dir="auto">{title}</h1>
            <TextField label=tr("te-name") value=form.title error=error disabled=form.saving autocomplete="off" />
            <RichText label=tr("mt-does") value=form.content.body disabled=form.saving files=None />
            <AttachFiles form=form.content can_edit=true attach=Some(acts.attach) />
            <div class="hi-foot hi-foot-wide" class:at-foot=phone>
                <Button label=tr("wb-save") disabled=waits busy=form.saving on_click=acts.save_job />
            </div>
        </Page>
        <LeaveQuestion leaving=leaving title=tr("te-leave") stay=tr("te-stay") lost=lost />
    }
}
