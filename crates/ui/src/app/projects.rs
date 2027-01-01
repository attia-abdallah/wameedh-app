//! Projects (P6.06 to P6.08): the tab, a project, asking to join, answering who asks, and
//! making one. The lists and what was opened are kept on the device, to show offline.

use super::{Nav, Route, Screen, finder, project_space, task_editor};
use crate::screens::audience::unfinished;
use crate::screens::project::{Acts as ProjectActs, Asking, PageState, Project};
use crate::screens::project_form::{ProjectForm, ProjectFormPage};
use crate::screens::project_requests::{
    Acts as RequestsActs, Answering, ProjectRequests, RequestsState,
};
use crate::screens::projects::{Acts, Beside, HomeState, Menu, Projects};
use crate::screens::shell::TabId;
use crate::shared::kept::{kept, shown_or_kept};
use crate::shared::leaving::{LeaveQuestion, Leaving};
use crate::shared::load::Load;
use crate::shared::names::OpensPerson;
use leptos::prelude::*;
use wameedh_core::ErrorCode;
use wameedh_core::date::Day;
use wameedh_supa::people::Catalogue;
use wameedh_supa::projects::{Change, Home, Page, Request};

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    pub beside: RwSignal<Beside>,
    /// On a phone, a page over the tab: no tab bar under it.
    pub paged: Signal<bool>,
    /// The tab, or that page.
    pub screen: Screen,
    /// Opens one of its places, once the section shows.
    pub go: Callback<Beside>,
    /// The project space of their own project, from Me.
    pub mine: Callback<()>,
}

pub fn start(
    nav: Nav,
    today: Day,
    catalogue: RwSignal<Catalogue>,
    editor: task_editor::Section,
) -> Section {
    let Nav {
        account,
        offline,
        pc,
        pc_section,
        route,
        tab,
        ui,
        ..
    } = nav;
    let state = RwSignal::new(HomeState::Loading);
    let loaded_at = RwSignal::new(None::<String>);
    let beside = RwSignal::new(Beside::List);
    let hidden = RwSignal::new(false);
    let one = RwSignal::new(PageState::Loading);
    let requests = RwSignal::new(RequestsState::Loading);
    let menu = Menu::new();
    let asking = Asking::new();
    let answering = Answering::new();
    let form = ProjectForm::new();
    let opens = use_context::<OpensPerson>();
    let person = Callback::new(move |who: (String, String)| {
        if let Some(OpensPerson(open)) = opens {
            open.run(who);
        }
    });
    let user = move || {
        account
            .session
            .with(|s| s.as_ref().map(|s| s.user.id.clone()))
    };
    let whose = move || untrack(user).unwrap_or_else(|| "visitor".into());

    // Reading ----------------------------------------------------------------------
    let load = move || {
        let who = whose();
        leptos::task::spawn_local(async move {
            let got = match crate::session::supa() {
                Some(supa) => {
                    let session = account.session.get_untracked();
                    supa.projects_home(session.as_ref()).await
                }
                None => Err(ErrorCode::D503),
            };
            if whose() != who {
                return;
            }
            let failed = got.is_err();
            let key = format!("wameedh.projects.{who}");
            let new = shown_or_kept(got, &key);
            if failed
                && matches!(new, Load::Error(_))
                && state.with_untracked(|s| matches!(s, Load::Ready(_)))
            {
                return;
            }
            loaded_at.set(failed.then(|| kept::<Home>(&key).map(|k| k.1)).flatten());
            state.set(new);
        });
    };
    let open_id = move || {
        beside.with_untracked(|b| match b {
            Beside::Project(id) => Some(id.clone()),
            _ => None,
        })
    };
    let load_one = move || {
        let Some(id) = open_id() else { return };
        let who = whose();
        leptos::task::spawn_local(async move {
            let got = match crate::session::supa() {
                Some(supa) => {
                    let session = account.session.get_untracked();
                    supa.project_page(session.as_ref(), &id).await
                }
                None => Err(ErrorCode::D503),
            };
            if whose() != who || open_id().as_ref() != Some(&id) {
                return;
            }
            let new = shown_or_kept(got, &format!("wameedh.project.{who}.{id}"));
            let ready = |l: &PageState| matches!(l, Load::Ready(_));
            // Gone meanwhile, it says so; another failure leaves what shows.
            let gone = matches!(&new, Load::Error(c) if c == "W-404");
            if ready(&new) || gone || !one.with_untracked(ready) {
                one.set(new);
            }
        });
    };
    let load_requests = move || {
        account.read_kept(
            requests,
            "project_requests".into(),
            move || beside.with_untracked(|b| *b == Beside::Requests),
            async |supa, s| supa.project_requests(&s, None).await,
        );
    };

    let here = Memo::new(move |_| {
        route.with(|r| *r == Route::Tabs)
            && if pc.get() {
                pc_section.get() == "projects"
            } else {
                tab.get() == TabId::Projects
            }
    });
    // Read each time the section opens, and when somebody signs in or out.
    Effect::new(move |was: Option<Option<String>>| {
        let who = user();
        if was.as_ref().is_some_and(|w| *w != who) {
            state.set(HomeState::Loading);
            one.set(PageState::Loading);
            requests.set(RequestsState::Loading);
            hidden.set(false);
            menu.close();
            answering.clear();
            form.end();
            // What a visitor was reading stays open once they are in.
            if was.flatten().is_some() {
                asking.clear();
                beside.set(Beside::List);
            } else {
                load_one();
            }
        }
        if here.get() {
            load();
        }
        who
    });
    // Another section closes what was open in it.
    Effect::new(move |was: Option<bool>| {
        let now = here.get();
        if was == Some(true) && !now && route.with_untracked(|r| *r == Route::Tabs) {
            beside.set(Beside::List);
            form.open.set(false);
        }
        now
    });
    // Its place pressed again: back to the list.
    Effect::new(move |was: Option<()>| {
        tab.track();
        pc_section.track();
        if was.is_some() && here.get_untracked() {
            beside.set(Beside::List);
            form.open.set(false);
        }
    });
    Effect::new(move |was: Option<Beside>| {
        let now = beside.get();
        if was.as_ref() != Some(&now) {
            match &now {
                Beside::List => {
                    if was.is_some() {
                        load();
                    }
                }
                Beside::Project(_) => {
                    asking.clear();
                    one.set(PageState::Loading);
                    load_one();
                }
                Beside::Requests => {
                    answering.clear();
                    load_requests();
                }
                // The project space reads its own.
                Beside::Space(_) | Beside::Task(..) | Beside::Mine => {}
            }
        }
        now
    });
    Effect::new(move |was: Option<bool>| {
        let off = offline.get();
        if was == Some(true) && !off && here.get_untracked() {
            load();
            load_one();
            if beside.with_untracked(|b| *b == Beside::Requests) {
                load_requests();
            }
        }
        off
    });

    let space = project_space::start(
        nav,
        beside,
        state,
        editor,
        person,
        Callback::new(move |()| load()),
    );

    // Asking to join ---------------------------------------------------------------
    let send = move |take_back: bool| {
        let Some(id) = open_id() else { return };
        if asking.busy.get_untracked() {
            return;
        }
        asking.busy.set(true);
        asking.failed.set(None);
        let (part, why) = (asking.part.get_untracked(), asking.why.get_untracked());
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) if take_back => supa.withdraw_project_request(&s, &id).await,
                Ok((supa, s)) => supa.ask_project(&s, &id, part.trim(), why.trim()).await,
                Err(code) => Err(code),
            };
            // Answered while it was being taken back: the page says what.
            let got = match got {
                Err(ErrorCode::W404) if take_back => Ok(()),
                got => got,
            };
            if open_id().as_ref() == Some(&id) {
                load_one();
                asking.busy.set(false);
                match got {
                    Ok(()) => asking.clear(),
                    Err(code) => asking.failed.set(Some(code.as_str().into())),
                }
            }
        });
    };

    // Answering --------------------------------------------------------------------
    let answer = Callback::new(move |(id, accept, word): (String, bool, String)| {
        if answering.busy.with_untracked(Option::is_some) {
            return;
        }
        answering.busy.set(Some(id.clone()));
        answering.failed.set(None);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => {
                    supa.answer_project_request(&s, &id, accept, word.trim())
                        .await
                }
                Err(code) => Err(code),
            };
            answering.busy.set(None);
            match got {
                Ok(()) => {
                    answering.open.set(false);
                    // It stays where it was, with what was answered.
                    requests.update(|l| {
                        if let Load::Ready(all) = l {
                            answered(all, &id, accept, today);
                        }
                    });
                    load();
                }
                Err(code) => {
                    // Somebody answered first: the list shows it.
                    if code == ErrorCode::D409 {
                        load_requests();
                    }
                    answering.failed.set(Some((id, code.as_str().into())));
                }
            }
        });
    });

    // Its menu ---------------------------------------------------------------------
    let change = Callback::new(move |(id, what): (String, Change)| {
        menu.failed.set(None);
        menu.busy.set(true);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.set_project(&s, &id, &what).await,
                Err(code) => Err(code),
            };
            menu.busy.set(false);
            match got {
                Ok(()) => {
                    menu.of.update(|r| {
                        if let Some(r) = r.as_mut().filter(|r| r.id == id) {
                            match &what {
                                Change::Shown(on) => {
                                    r.hidden_on = (!on).then(|| today.iso());
                                }
                                Change::ShowTeam(on) => r.show_team = *on,
                                Change::Mentor(_) => {}
                            }
                        }
                    });
                    if matches!(what, Change::Mentor(_)) {
                        menu.mentor_open.set(false);
                    }
                    load();
                    load_one();
                }
                Err(code) => menu.failed.set(Some(code.as_str().into())),
            }
        });
    });
    let delete = Callback::new(move |id: String| {
        menu.busy.set(true);
        menu.failed.set(None);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.delete_project(&s, &id).await,
                Err(code) => Err(code),
            };
            menu.busy.set(false);
            match got {
                // Already gone is what was wanted.
                Ok(()) | Err(ErrorCode::W404) => {
                    menu.close();
                    state.update(|s| {
                        if let Load::Ready(h) = s {
                            h.projects.retain(|r| r.id != id);
                        }
                    });
                    load();
                    if open_id().as_ref() == Some(&id) {
                        beside.set(Beside::List);
                    }
                }
                Err(code) => menu.failed.set(Some(code.as_str().into())),
            }
        });
    });
    let edits = move || account.signed_in();
    finder::answer(account, menu.finder, edits);
    finder::answer(account, form.finder, edits);

    // Making one, and changing one ----------------------------------------------------
    let edit = Callback::new(move |id: String| {
        if form.reading.get_untracked() {
            return;
        }
        form.reading.set(true);
        leptos::task::spawn_local(async move {
            let got: Result<Page, ErrorCode> = match account.server() {
                Ok((supa, s)) => supa.project_page(Some(&s), &id).await,
                Err(code) => Err(code),
            };
            form.reading.set(false);
            match got {
                Ok(p) => form.edit(&p),
                // Back in its menu, with what went wrong.
                Err(code) => {
                    menu.failed.set(Some(code.as_str().into()));
                    menu.open.set(true);
                }
            }
        });
    });
    Effect::new(move |_| {
        if !form.open.get()
            || !form
                .audience
                .subjects
                .with_untracked(|s| s.questions.is_empty())
        {
            return;
        }
        leptos::task::spawn_local(async move {
            if let Ok((supa, s)) = account.server()
                && let Ok(subs) = supa.audience_subjects(&s).await
            {
                form.audience.subjects.set(subs);
            }
        });
    });
    // Counted as the rule changes; the last answer for the rule shown wins.
    Effect::new(move |_| {
        let rule = form.audience.rule.get();
        if !form.who_open.get() || unfinished(&rule).is_some() {
            return;
        }
        leptos::task::spawn_local(async move {
            if let Ok((supa, s)) = account.server()
                && let Ok(c) = supa.audience_count(&s, &rule).await
                && form.audience.rule.with_untracked(|r| *r == rule)
            {
                form.audience.count.set(Some(c));
            }
        });
    });
    let save = Callback::new(move |()| {
        if form.saving.get_untracked() {
            return;
        }
        form.saving.set(true);
        form.failed.set(None);
        let draft = untrack(|| form.written());
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.save_project(&s, &draft).await,
                Err(code) => Err(code),
            };
            form.saving.set(false);
            match got {
                Ok(()) => {
                    form.end();
                    hidden.set(!draft.shown);
                    load();
                    load_one();
                }
                Err(code) => form.failed.set(Some(code.as_str().into())),
            }
        });
    });

    let to = move |b: Beside| {
        form.open.set(false);
        if beside.with_untracked(|x| *x != b) {
            beside.set(b);
        }
    };
    let acts = Acts {
        open: Callback::new(move |id| to(Beside::Project(id))),
        space: Callback::new(move |id| to(Beside::Space(id))),
        requests: Callback::new(move |()| to(Beside::Requests)),
        list: Callback::new(move |()| to(Beside::List)),
        add: Callback::new(move |()| form.add()),
        edit,
        change,
        delete,
        retry: Callback::new(move |()| {
            state.set(HomeState::Loading);
            load();
        }),
        inbox: nav.to_inbox,
    };
    let one_acts = ProjectActs {
        back: acts.list,
        space: acts.space,
        retry: Callback::new(move |()| {
            one.set(PageState::Loading);
            load_one();
        }),
        person,
        ask: Callback::new(move |()| send(false)),
        withdraw: Callback::new(move |()| send(true)),
        log_in: Callback::new(move |()| route.set(Route::LogIn)),
        create: Callback::new(move |()| route.set(Route::CreateAccount)),
    };
    let requests_acts = RequestsActs {
        back: acts.list,
        retry: Callback::new(move |()| {
            requests.set(RequestsState::Loading);
            load_requests();
        }),
        person,
        answer,
    };
    // A mentor of one project has its name over the title.
    let only = Signal::derive(move || {
        let me = user();
        state.with(|s| match s {
            Load::Ready(h) if !h.edits => {
                let mut mine = h.projects.iter().filter(|r| r.mentored_by(me.as_deref()));
                match (mine.next(), mine.next()) {
                    (Some(r), None) => Some(r.name.clone()),
                    _ => None,
                }
            }
            _ => None,
        })
    });
    let screen = move |phone: bool| {
        let the_form = ViewFn::from(move || {
            let changed = Signal::derive(move || form.changed());
            let leaving = Leaving::page(form.open, changed, form.saving.into());
            let words = move |k: &'static str| {
                Signal::derive(move || crate::i18n::t(ui.lang.get(), k, None))
            };
            view! {
                <ProjectFormPage form=form phone=phone catalogue=catalogue offline=offline on_save=save on_back=leaving.close() />
                <LeaveQuestion leaving=leaving title=words("rce-leave") stay=words("rce-stay") />
            }
        });
        let the_one = ViewFn::from(move || {
            view! {
                <Project state=one asking=asking acts=one_acts today=today phone=phone
                    visitor=Signal::derive(move || !account.signed_in()) offline=offline />
            }
        });
        let the_requests = ViewFn::from(move || {
            view! {
                <ProjectRequests state=requests answering=answering acts=requests_acts today=today phone=phone
                    only=only offline=offline />
            }
        });
        let home = {
            let (the_form, the_one, the_requests) =
                (the_form.clone(), the_one.clone(), the_requests.clone());
            move || {
                view! {
                    <Projects state=state beside=beside hidden=hidden menu=menu acts=acts today=today phone=phone
                        me=Signal::derive(user) inbox=nav.inbox offline=offline loaded_at=loaded_at writing=form.open
                        form=the_form.clone() one=the_one.clone() requests=the_requests.clone()
                        space=ViewFn::from(move || space.run(phone)) />
                }
                .into_any()
            }
        };
        if !phone {
            return home();
        }
        let what = Memo::new(move |_| match (form.open.get(), beside.get()) {
            (true, _) => 0,
            (_, Beside::List) => 1,
            (_, Beside::Project(_)) => 2,
            (_, Beside::Requests) => 3,
            _ => 4,
        });
        (move || match what.get() {
            0 => view! { <div class="pj pj-paged">{the_form.run()}</div> }.into_any(),
            1 => home(),
            2 => view! { <div class="pj pj-paged">{the_one.run()}</div> }.into_any(),
            3 => view! { <div class="pj pj-paged">{the_requests.run()}</div> }.into_any(),
            _ => view! { <div class="pj pj-paged">{space.run(true)}</div> }.into_any(),
        })
        .into_any()
    };
    Section {
        beside,
        paged: Signal::derive(move || form.open.get() || beside.with(|b| *b != Beside::List)),
        screen: Callback::new(screen),
        go: Callback::new(to),
        mine: Callback::new(move |()| {
            if pc.get_untracked() {
                pc_section.set("projects");
            } else {
                tab.set(TabId::Projects);
            }
            // The section opens on its list first.
            set_timeout(move || beside.set(Beside::Mine), std::time::Duration::ZERO);
        }),
    }
}

/// The request as it stands once it was answered here.
fn answered(all: &mut [Request], id: &str, accept: bool, today: Day) {
    let Some(r) = all.iter_mut().find(|r| r.id == id) else {
        return;
    };
    r.status = if accept { "accepted" } else { "refused" }.into();
    r.by_me = true;
    r.on = today.iso();
}
