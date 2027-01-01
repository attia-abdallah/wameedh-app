//! Projects (P6.06, R64 to R66): the reader's own, those open to join, and for who makes them
//! the hidden ones and each one's menu. On a phone the tab itself (235:81038), on PC the hub
//! 400 wide with the list, a project or the requests beside it (235:82547, 235:83017).

use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::projects::{Change, Home, Row};

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, IconButton, ListCard, ListRow, RowEnd, Sheet, SkeletonRow, StateBlock,
};
use crate::i18n::{Sentences, t};
use crate::icons::{Icon, IconView};
use crate::screens::contacts::{comma, not_loaded, offline_line};
use crate::screens::no_posts::Finder;
use crate::screens::project_space::next_line;
use crate::screens::shell::InboxBell;
use crate::screens::ticket::failure;
use crate::screens::ticket_words::{args, day_said, found_under};
use crate::shared::direction::dir_of;
use crate::shared::load::Load;

pub type HomeState = Load<Home>;

/// What stands beside the hub on PC, or over the tab on a phone.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Beside {
    #[default]
    List,
    Project(String),
    /// The requests to join.
    Requests,
    /// The project space (P6.19), and one of its tasks.
    Space(String),
    Task(String, String),
    /// The space of whichever project the reader is on.
    Mine,
}

/// What a row's menu is doing.
#[derive(Clone, Copy)]
pub struct Menu {
    pub open: RwSignal<bool>,
    pub of: RwSignal<Option<Row>>,
    pub deleting: RwSignal<bool>,
    pub mentor_open: RwSignal<bool>,
    pub finder: Finder,
    /// Who was found and pressed, before "Make mentor": id and name.
    pub picked: RwSignal<Option<(String, String)>>,
    pub busy: RwSignal<bool>,
    pub failed: RwSignal<Option<String>>,
}

impl Menu {
    pub fn new() -> Self {
        Self {
            open: RwSignal::new(false),
            of: RwSignal::new(None),
            deleting: RwSignal::new(false),
            mentor_open: RwSignal::new(false),
            finder: Finder::new(),
            picked: RwSignal::new(None),
            busy: RwSignal::new(false),
            failed: RwSignal::new(None),
        }
    }

    pub fn show(&self, r: Row) {
        self.of.set(Some(r));
        self.failed.set(None);
        self.open.set(true);
    }

    pub fn choose_mentor(&self) {
        self.finder.words.set(String::new());
        self.picked.set(None);
        self.failed.set(None);
        self.mentor_open.set(true);
    }

    pub fn close(&self) {
        for s in [self.open, self.deleting, self.mentor_open, self.busy] {
            s.set(false);
        }
        self.failed.set(None);
    }
}

impl Default for Menu {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Copy)]
pub struct Acts {
    pub open: Callback<String>,
    /// The project space of one's own.
    pub space: Callback<String>,
    pub requests: Callback<()>,
    pub list: Callback<()>,
    pub add: Callback<()>,
    pub edit: Callback<String>,
    pub change: Callback<(String, Change)>,
    pub delete: Callback<String>,
    pub retry: Callback<()>,
    pub inbox: Callback<()>,
}

/// "2 places", or nothing when there is no limit.
fn places(lang: Lang, r: &Row) -> Option<String> {
    let n = r.left.filter(|n| *n > 0)?;
    Some(t(lang, "prj-n-places", Some(&args([("n", n.into())]))))
}

pub fn mentor_line(lang: Lang, r: &Row) -> String {
    match &r.mentor {
        Some(m) => t(
            lang,
            "prj-mentor-name",
            Some(&args([("name", m.name.clone().into())])),
        ),
        None => t(lang, "prj-no-mentor", None),
    }
}

/// "Mentor Mehdi Saadi. Looking for firmware and PCB design, 2 places".
pub fn row_line(lang: Lang, r: &Row, today: Day) -> String {
    let last = match (&r.hidden_on, &r.looking) {
        (Some(day), _) => t(
            lang,
            "prj-hidden-since",
            Some(&args([("day", day_said(lang, day, today).into())])),
        ),
        _ if r.left == Some(0) => t(lang, "prj-none-left", None),
        (None, Some(what)) => {
            let what = t(
                lang,
                "prj-looking-for",
                Some(&args([("what", what.clone().into())])),
            );
            [Some(what), places(lang, r)]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(comma(lang))
        }
        (None, None) => places(lang, r).unwrap_or_default(),
    };
    [mentor_line(lang, r), last]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .sentences()
}

#[component]
pub fn Projects(
    #[prop(into)] state: Signal<HomeState>,
    beside: RwSignal<Beside>,
    /// Which list shows, for who sees the hidden ones.
    hidden: RwSignal<bool>,
    menu: Menu,
    acts: Acts,
    today: Day,
    phone: bool,
    /// Whose account it is.
    #[prop(into)]
    me: Signal<Option<String>>,
    #[prop(into)] inbox: Signal<u32>,
    #[prop(into)] offline: Signal<bool>,
    #[prop(into)] loaded_at: Signal<Option<String>>,
    /// Being made or changed: it stands where the list would.
    #[prop(into)]
    writing: Signal<bool>,
    form: ViewFn,
    one: ViewFn,
    requests: ViewFn,
    space: ViewFn,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let home = Memo::new(move |_| {
        state.with(|s| match s {
            Load::Ready(h) => Some(h.clone()),
            _ => None,
        })
    });
    let edits = Memo::new(move |_| home.with(|h| h.as_ref().is_some_and(|h| h.edits)));
    let all = Memo::new(move |_| home.with(|h| h.as_ref().is_some_and(|h| h.all)));
    let answers = Memo::new(move |_| home.with(|h| h.as_ref().is_some_and(Home::answers)));
    let waiting = Memo::new(move |_| home.with(|h| h.as_ref().map_or(0, |h| h.waiting)));
    let count = move |of: fn(&Row) -> bool| {
        home.with(|h| {
            h.as_ref()
                .map_or(0, |h| h.projects.iter().filter(|r| of(r)).count() as u32)
        })
    };
    let n_of =
        move |key: &'static str, n: u32| t(ui.lang.get(), key, Some(&args([("n", n.into())])));

    let mine = move || {
        let lang = ui.lang.get();
        let rows: Vec<Row> = home.with(|h| {
            h.iter()
                .flat_map(|h| h.projects.iter().filter(|r| r.mine).cloned())
                .collect()
        });
        rows.into_iter()
            .map(|r| {
                let id = r.id.clone();
                let line = if r.mentored_by(me.get().as_deref()) {
                    t(lang, "prj-you-mentor", None)
                } else {
                    [mentor_line(lang, &r)]
                        .into_iter()
                        .chain(next_line(lang, &r))
                        .collect::<Vec<_>>()
                        .sentences()
                };
                view! {
                    <button type="button" class="pj-mine" on:click=move |_| acts.space.run(id.clone())>
                        <span class="t-label pj-quiet">{t(lang, "prj-yours", None)}</span>
                        <span class="t-headline" dir=dir_of(&r.name)>{r.name.clone()}</span>
                        <span class="t-body pj-quiet">{line}</span>
                    </button>
                }
            })
            .collect_view()
    };
    let segment = move |on: Signal<bool>, label: Signal<String>, go: Callback<()>| {
        view! {
            <button type="button" class="pj-segment t-label" aria-pressed=move || on.get().to_string()
                on:click=move |_| go.run(())>{label}</button>
        }
    };
    let segments = move || {
        let rows = all.get();
        let asked = phone && answers.get();
        (rows || asked).then(|| {
            view! {
                <div class="pj-segments" role="group" aria-label=tr("tab-projects")>
                    {rows.then(|| view! {
                        {segment(Signal::derive(move || !hidden.get()), Signal::derive(move || n_of("prj-shown-n", count(|r| r.hidden_on.is_none()))),
                            Callback::new(move |()| hidden.set(false)))}
                        {segment(hidden.into(), Signal::derive(move || n_of("prj-hidden-n", count(|r| r.hidden_on.is_some()))),
                            Callback::new(move |()| hidden.set(true)))}
                    })}
                    {asked.then(|| segment(Signal::stored(false), Signal::derive(move || n_of("prj-requests-n", waiting.get())), acts.requests))}
                </div>
            }
        })
    };
    let row = move |r: Row| {
        let lang = ui.lang.get();
        let line = row_line(lang, &r, today);
        let id = r.id.clone();
        let of = r.clone();
        let more = t(
            lang,
            "prj-more",
            Some(&args([("name", r.name.clone().into())])),
        );
        view! {
            <div class="pj-row">
                <button type="button" class="pj-open" on:click=move |_| acts.open.run(id.clone())>
                    <span class="pj-words">
                        <span class="t-headline" dir=dir_of(&r.name)>{r.name.clone()}</span>
                        {r.about.map(|a| view! { <span class="t-body pj-quiet" dir=dir_of(&a)>{a.clone()}</span> })}
                        <span class="t-caption pj-quiet">{line}</span>
                    </span>
                    {(!edits.get()).then(|| view! { <IconView icon=Icon::Chevron size=20 /> })}
                </button>
                {edits.get().then(|| view! {
                    <IconButton icon=Icon::More label=more on_click=Callback::new(move |_| menu.show(of.clone())) />
                })}
            </div>
        }
    };
    let rows = move || {
        let lang = ui.lang.get();
        let h = match state.get() {
            Load::Loading => {
                return view! {
                    <div class="ib-loading" role="status" aria-label=tr("prj-loading")>
                        {(0..4).map(|_| view! { <SkeletonRow /> }).collect_view()}
                    </div>
                }
                .into_any();
            }
            Load::Error(code) => return not_loaded(lang, "prj-error", code, acts.retry),
            Load::Ready(h) => h,
        };
        let shown: Vec<Row> = h
            .projects
            .into_iter()
            .filter(|r| match h.all {
                true => r.hidden_on.is_some() == hidden.get(),
                false => r.open(),
            })
            .collect();
        if shown.is_empty() {
            let title = if h.all && hidden.get() {
                "prj-none-hidden"
            } else {
                "prj-none"
            };
            return view! { <StateBlock icon=Icon::Projects title=tr(title) body="" /> }.into_any();
        }
        view! { <div class="pj-rows">{shown.into_iter().map(row).collect_view()}</div> }.into_any()
    };
    let old = move || {
        let lang = ui.lang.get();
        let at = loaded_at.get();
        (offline.get() || at.is_some()).then(|| offline_line(lang, at))
    };
    let menus = view! { <ProjectMenu menu=menu acts=acts /> };

    if phone {
        return view! {
            <div class="pj pj-phone">
                <header class="pj-top">
                    <h1 class="t-large-title">{tr("tab-projects")}</h1>
                    {move || edits.get().then(|| view! {
                        <Button label=tr("prj-new") kind=ButtonKind::Quiet on_click=acts.add />
                    })}
                    <InboxBell count=inbox on_click=acts.inbox />
                </header>
                {old}
                {mine}
                {segments}
                {move || (home.with(Option::is_some) && !all.get()).then(|| view! {
                    <h2 class="t-headline pj-head">{tr("prj-open")}</h2>
                })}
                {rows}
                {menus}
            </div>
        }
        .into_any();
    }
    let on = move |want: fn(&Beside) -> bool| {
        Signal::derive(move || beside.with(want) && !writing.get())
    };
    let hub = move || {
        view! {
            <ListCard>
                <ListRow title=tr("prj-to-join") caption=Signal::derive(move || n_of("prj-n-open", count(Row::open)))
                    selected=on(|b| matches!(b, Beside::List | Beside::Project(_) | Beside::Mine)) end=RowEnd::Chevron on_click=acts.list />
                {answers.get().then(|| view! {
                    <ListRow title=tr("prj-requests") caption=Signal::derive(move || n_of("prj-n-waiting", waiting.get()))
                        selected=on(|b| *b == Beside::Requests) end=RowEnd::Chevron on_click=acts.requests />
                })}
            </ListCard>
        }
    };
    let list = ViewFn::from(move || {
        view! {
            <div class="pj-pane">
                <header class="pj-top">
                    <h1 class="t-large-title">{tr("prj-to-join")}</h1>
                    {move || edits.get().then(|| view! { <Button label=tr("prj-new") on_click=acts.add /> })}
                </header>
                {segments}
                {rows}
            </div>
        }
    });
    let what = Memo::new(move |_| match (writing.get(), beside.get()) {
        (true, _) => 0,
        (_, Beside::List) => 1,
        (_, Beside::Project(_)) => 2,
        (_, Beside::Requests) => 3,
        _ => 4,
    });
    view! {
        <div class="pj pc-main pj-pc">
            <section class="pj-hub" aria-label=tr("tab-projects")>
                <h2 class="t-title">{tr("tab-projects")}</h2>
                {old}
                {mine}
                {move || home.with(Option::is_some).then(hub)}
            </section>
            <section class="pj-content">
                {move || match what.get() {
                    0 => form.run(),
                    1 => list.run(),
                    2 => one.run(),
                    3 => requests.run(),
                    _ => space.run(),
                }}
            </section>
            {menus}
        </div>
    }
    .into_any()
}

/// The windows of one project: its menu (235:81834), who mentors it (235:82473), and that it
/// is to be deleted (235:82517).
#[component]
pub fn ProjectMenu(menu: Menu, acts: Acts) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let name = move || {
        menu.of
            .with(|r| r.as_ref().map(|r| r.name.clone()).unwrap_or_default())
    };
    let id = move || menu.of.with_untracked(|r| r.as_ref().map(|r| r.id.clone()));
    let named = move |key: &'static str| {
        Signal::derive(move || t(ui.lang.get(), key, Some(&args([("name", name().into())]))))
    };
    let failed = move || failure(ui.lang.get(), "prj-not-saved", menu.failed.get());
    let mentor = Signal::derive(move || {
        menu.of
            .with(|r| {
                r.as_ref()
                    .and_then(|r| r.mentor.as_ref().map(|m| m.name.clone()))
            })
            .unwrap_or_else(|| t(ui.lang.get(), "prj-no-mentor", None))
    });
    // The switches show what is being saved; when it isn't, they go back.
    let shown = RwSignal::new(true);
    let team = RwSignal::new(true);
    Effect::new(move |_| {
        menu.of.with(|r| {
            if let Some(r) = r {
                shown.set(r.hidden_on.is_none());
                team.set(r.show_team);
            }
        });
        let _ = menu.failed.get();
    });
    let follow = move |on: RwSignal<bool>, was: fn(&Row) -> bool, change: fn(bool) -> Change| {
        Effect::new(move |_| {
            let now = on.get();
            let Some((id, before)) = menu
                .of
                .with_untracked(|r| r.as_ref().map(|r| (r.id.clone(), was(r))))
            else {
                return;
            };
            if menu.open.get_untracked() && now != before {
                acts.change.run((id, change(now)));
            }
        });
    };
    follow(shown, |r| r.hidden_on.is_none(), Change::Shown);
    follow(team, |r| r.show_team, Change::ShowTeam);
    let go = move |then: Callback<String>| {
        Callback::new(move |()| {
            if let Some(id) = id() {
                menu.open.set(false);
                then.run(id);
            }
        })
    };
    let ask_delete = Callback::new(move |()| {
        menu.open.set(false);
        menu.failed.set(None);
        menu.deleting.set(true);
    });
    let delete = Callback::new(move |()| {
        if let Some(id) = id() {
            acts.delete.run(id);
        }
    });
    let delete_says = Signal::derive(move || {
        let n = menu.of.with(|r| r.as_ref().map_or(0, |r| r.people));
        let lang = ui.lang.get();
        let leaves = t(lang, "prj-delete-leaves", None);
        if n == 0 {
            return leaves;
        }
        let told = t(lang, "prj-delete-told", Some(&args([("n", n.into())])));
        format!("{leaves} {told}")
    });
    let make = Callback::new(move |()| {
        if let (Some(id), Some((who, _))) = (id(), menu.picked.get_untracked()) {
            acts.change.run((id, Change::Mentor(who)));
        }
    });
    view! {
        <Sheet open=menu.open title=Signal::derive(name)>
            {failed}
            <ListCard>
                <ListRow title=tr("prj-edit") end=RowEnd::Chevron on_click=go(acts.edit) />
                <ListRow title=tr("prj-mentor") caption=mentor end=RowEnd::Chevron on_click=Callback::new(move |()| {
                    menu.open.set(false);
                    menu.choose_mentor();
                }) />
                <ListRow title=tr("prj-shown") end=RowEnd::Switch(shown) />
                <ListRow title=tr("prj-show-team") end=RowEnd::Switch(team) />
                <ListRow title=tr("prj-delete") destructive=true end=RowEnd::Nothing on_click=ask_delete />
            </ListCard>
        </Sheet>
        <MentorSheet open=menu.mentor_open finder=menu.finder picked=menu.picked name=Signal::derive(name)
            busy=menu.busy failed=menu.failed on_done=make />
        <Sheet open=menu.deleting title=named("prj-delete-title") body=delete_says confirm_dialog=true actions=Box::new(move || view! {
            {failed}
            <Button label=tr("prj-delete") kind=ButtonKind::Destructive busy=menu.busy on_click=delete />
            <Button label=tr("profile-cancel") kind=ButtonKind::Secondary on_click=Callback::new(move |()| menu.deleting.set(false)) />
        }.into_any()) />
    }
}

/// Who was found, one to press.
#[component]
pub fn FoundPeople(finder: Finder, picked: RwSignal<Option<(String, String)>>) -> impl IntoView {
    let ui = expect_context::<Ui>();
    move || {
        let lang = ui.lang.get();
        let all = finder.found.get();
        if all.is_empty() {
            return finder.none.get().then(|| {
                view! { <p class="t-body mee-none" role="status">{t(lang, "tg-none", None)}</p> }.into_any()
            });
        }
        let rows = all
            .into_iter()
            .map(|p| {
                let under = found_under(lang, &p).unwrap_or_default();
                let one = (p.id.clone(), p.name.clone());
                let id = p.id;
                let on =
                    Signal::derive(move || picked.with(|x| x.as_ref().is_some_and(|x| x.0 == id)));
                view! {
                    <ListRow title=p.name caption=under selected=on end=RowEnd::Nothing
                        on_click=Callback::new(move |()| picked.set(Some(one.clone()))) />
                }
            })
            .collect_view();
        Some(view! { <ListCard>{rows}</ListCard> }.into_any())
    }
}

/// Who mentors it: found by name, username or student ID, then made its mentor.
#[component]
pub fn MentorSheet(
    open: RwSignal<bool>,
    finder: Finder,
    picked: RwSignal<Option<(String, String)>>,
    #[prop(into)] name: Signal<String>,
    #[prop(into)] busy: Signal<bool>,
    #[prop(into)] failed: Signal<Option<String>>,
    on_done: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let title = Signal::derive(move || {
        let lang = ui.lang.get();
        match name.get() {
            n if n.trim().is_empty() => t(lang, "prj-mentor", None),
            n => t(lang, "prj-mentor-for", Some(&args([("name", n.into())]))),
        }
    });
    let gets = move || {
        picked.get().map(|(_, name)| {
            view! { <p class="t-body pj-quiet pj-gets">{t(ui.lang.get(), "prj-mentor-gets", Some(&args([("name", name.into())])))}</p> }
        })
    };
    view! {
        <Sheet open=open title=title form=true actions=Box::new(move || view! {
            <Button label=tr("profile-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |()| open.set(false)) />
            <Button label=tr("prj-make-mentor") busy=busy disabled=Signal::derive(move || picked.with(Option::is_none)) on_click=on_done />
        }.into_any())>
            <crate::controls::TextField label=tr("prj-find-mentor") value=finder.words autocomplete="off" />
            <FoundPeople finder=finder picked=picked />
            {gets}
            {move || failure(ui.lang.get(), "prj-not-saved", failed.get())}
        </Sheet>
    }
}
