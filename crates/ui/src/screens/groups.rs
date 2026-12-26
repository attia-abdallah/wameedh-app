//! P2.05 Groups and teams (769:792203, 769:792389, teams 769:792595, phone 83:11283): who is
//! in which group of a workshop, and one level down in which team, the same page for both. A
//! click on a column's heading makes it the one names go into; a click on a name puts them
//! there; a name can be dragged to any column too; its menu locks, moves and takes out.
//! Seats and people per team show how full a column is, and never refuse anyone.

use std::collections::HashSet;

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::places::{Mentor, Place, Placed, Places, Team};

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, ChoiceMenu, IconButton, ListCard, ListRow, RowEnd, Select, SelectOption,
    Sheet, SkeletonRow, StateBlock, TextField,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::applications::message;
use crate::screens::contacts::{not_loaded, offline_line};
use crate::screens::no_posts::Finder;
use crate::screens::tagging::PersonSearch;
use crate::screens::workshop_page::instructors_line;
use crate::shared::load::Load;

pub type GroupsState = Load<Places>;

/// How many people a column shows before "26 more".
const SHOWN: usize = 4;

/// The groups of a workshop, or the teams of one of its groups (none: of the workshop).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Level {
    Groups,
    Teams(Option<String>),
}

impl Level {
    /// Where the page opens: a workshop without groups goes straight to its teams.
    pub fn first(p: &Places) -> Self {
        if p.groups.is_empty() {
            Level::Teams(None)
        } else {
            Level::Groups
        }
    }
    /// The column a person is in, at this level.
    pub fn column(&self, p: &Place) -> Option<String> {
        match self {
            Level::Groups => p.grp.clone(),
            Level::Teams(_) => p.team.clone(),
        }
    }
    pub fn locked(&self, p: &Place) -> bool {
        match self {
            Level::Groups => p.grp.is_some() && p.grp_locked,
            Level::Teams(_) => p.team.is_some() && p.team_locked,
        }
    }
    /// The same person in another column. Another group is another set of teams.
    pub fn moved(&self, p: &Place, to: Option<String>) -> Place {
        let mut new = p.clone();
        match self {
            Level::Groups => {
                if new.grp != to {
                    new.team = None;
                    new.team_locked = false;
                }
                new.grp = to;
                new.grp_locked = false;
            }
            Level::Teams(_) => {
                new.team = to;
                new.team_locked = false;
            }
        }
        new
    }
    pub fn lock(&self, p: &Place, locked: bool) -> Place {
        let mut new = p.clone();
        match self {
            Level::Groups => new.grp_locked = locked,
            Level::Teams(_) => new.team_locked = locked,
        }
        new
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Column {
    id: String,
    /// In a sentence: "group A", "team 2", "Soldering".
    short: String,
    title: String,
    line: Option<String>,
    /// How many it is for, when it says.
    room_for: Option<u32>,
    people: Vec<Placed>,
}

pub fn named(lang: Lang, key: &str, name: &str) -> String {
    let mut a = FluentArgs::new();
    a.set("name", name.to_string());
    t(lang, key, Some(&a))
}

/// "Team 2" for the second one without a name of its own.
pub fn team_name(lang: Lang, all: &Places, team: &Team) -> String {
    team.name.clone().unwrap_or_else(|| {
        let n = all
            .teams_of(team.grp.as_deref())
            .position(|t| t.id == team.id)
            .map_or(1, |i| i + 1);
        named(lang, "gr-team", &n.to_string())
    })
}

/// "28 of 30", or how many when no number was set.
pub fn full(lang: Lang, n: usize, of: Option<u32>) -> String {
    let mut a = FluentArgs::new();
    a.set("n", n.to_string());
    match of {
        Some(of) => {
            a.set("all", of.to_string());
            t(lang, "gr-of", Some(&a))
        }
        None => n.to_string(),
    }
}

/// "L3, group 2".
fn who(lang: Lang, p: &Placed) -> Option<String> {
    let class = p.class.as_deref().map(|c| named(lang, "gr-class", c));
    let parts: Vec<String> = [p.level.clone(), class].into_iter().flatten().collect();
    (!parts.is_empty()).then(|| parts.join(if lang == Lang::Ar { "، " } else { ", " }))
}

fn columns(lang: Lang, all: &Places, level: &Level) -> Vec<Column> {
    match level {
        Level::Groups => all
            .groups
            .iter()
            .map(|g| Column {
                id: g.id.clone(),
                short: named(lang, "gr-group-in", &g.name),
                title: [Some(named(lang, "gr-group", &g.name)), g.room.clone()]
                    .into_iter()
                    .flatten()
                    .collect::<Vec<_>>()
                    .join(if lang == Lang::Ar { "، " } else { ", " }),
                line: instructors_line(lang, &g.instructors),
                room_for: g.seats,
                people: all.in_group(Some(&g.id)).cloned().collect(),
            })
            .collect(),
        Level::Teams(grp) => all
            .teams_of(grp.as_deref())
            .map(|team| Column {
                id: team.id.clone(),
                short: team_name(lang, all, team),
                title: team_name(lang, all, team),
                line: Some(match &team.mentor {
                    Some(m) => named(lang, "gr-mentor-is", &m.name),
                    None => t(lang, "gr-no-mentor", None),
                }),
                room_for: Some(team.people),
                people: all
                    .people
                    .iter()
                    .filter(|p| p.place.team.as_deref() == Some(&team.id))
                    .cloned()
                    .collect(),
            })
            .collect(),
    }
}

/// Everyone this page is about: accepted into the workshop, or in this group.
fn everyone(all: &Places, level: &Level) -> Vec<Placed> {
    match level {
        Level::Groups => all.people.clone(),
        Level::Teams(grp) => all.in_group(grp.as_deref()).cloned().collect(),
    }
}

/// The team being made or changed in its sheet.
#[derive(Clone, Copy)]
pub struct TeamForm {
    pub open: RwSignal<bool>,
    /// The team, an empty id for a new one.
    pub team: RwSignal<Team>,
    pub name: RwSignal<String>,
    pub people: RwSignal<String>,
    pub mentor: RwSignal<Option<Mentor>>,
    pub finder: Finder,
    pub busy: RwSignal<bool>,
    pub failed: RwSignal<Option<String>>,
}

impl TeamForm {
    fn new() -> Self {
        Self {
            open: RwSignal::new(false),
            team: RwSignal::new(Team::default()),
            name: RwSignal::new(String::new()),
            people: RwSignal::new(String::new()),
            mentor: RwSignal::new(None),
            finder: Finder::new(),
            busy: RwSignal::new(false),
            failed: RwSignal::new(None),
        }
    }
    pub fn show(&self, team: Team, shown_name: String) {
        self.name.set(shown_name);
        self.people.set(if team.people > 0 {
            team.people.to_string()
        } else {
            String::new()
        });
        self.mentor.set(team.mentor.clone());
        self.finder.words.set(String::new());
        self.finder.found.set(Vec::new());
        self.finder.none.set(false);
        self.busy.set(false);
        self.failed.set(None);
        self.team.set(team);
        self.open.set(true);
    }
}

/// What the page shows besides the places; kept by the section.
#[derive(Clone, Copy)]
pub struct Look {
    pub level: RwSignal<Option<Level>>,
    /// The column names go into.
    pub target: RwSignal<Option<String>>,
    /// The person whose menu is open.
    pub menu: RwSignal<Option<String>>,
    /// The columns shown whole.
    pub whole: RwSignal<HashSet<String>>,
    /// What to put back, while Undo shows.
    pub undo: RwSignal<Option<Vec<Place>>>,
    /// How many Shuffle had no room for.
    pub left_out: RwSignal<u32>,
    /// What failed, and its code.
    pub failed: RwSignal<Option<(&'static str, String)>>,
    pub busy: RwSignal<bool>,
    /// Splitting into teams: its sheet, and how many people in each.
    pub splitting: RwSignal<bool>,
    /// Asking before all the teams go.
    pub removing: RwSignal<bool>,
    pub per_team: RwSignal<String>,
    pub form: TeamForm,
}

impl Look {
    pub fn new() -> Self {
        Self {
            level: RwSignal::new(None),
            target: RwSignal::new(None),
            menu: RwSignal::new(None),
            whole: RwSignal::new(HashSet::new()),
            undo: RwSignal::new(None),
            left_out: RwSignal::new(0),
            failed: RwSignal::new(None),
            busy: RwSignal::new(false),
            splitting: RwSignal::new(false),
            removing: RwSignal::new(false),
            per_team: RwSignal::new("5".into()),
            form: TeamForm::new(),
        }
    }
    /// Another level: nothing of the last one stays.
    pub fn go(&self, level: Option<Level>) {
        self.target.set(None);
        self.menu.set(None);
        self.whole.set(HashSet::new());
        self.undo.set(None);
        self.left_out.set(0);
        self.failed.set(None);
        self.splitting.set(false);
        self.removing.set(false);
        self.form.open.set(false);
        self.level.set(level);
    }
}

#[derive(Clone, Copy)]
pub struct Acts {
    /// Puts these people there; the section keeps what Undo needs.
    pub on_place: Callback<Vec<Place>>,
    pub on_undo: Callback<()>,
    pub on_shuffle: Callback<()>,
    /// The workshop's editor, where its groups are made.
    pub on_add_group: Callback<()>,
    pub on_save_team: Callback<Team>,
    pub on_make_teams: Callback<u32>,
    pub on_remove_teams: Callback<()>,
    /// Removes the one team open in its sheet.
    pub on_remove_team: Callback<String>,
    pub on_applications: Callback<()>,
    pub on_retry: Callback<()>,
    pub on_back: Callback<()>,
}

/// A name held and dragged: whose, how far, and the column under it.
#[derive(Clone, Copy)]
struct Drag {
    who: RwSignal<Option<String>>,
    by: RwSignal<(f64, f64)>,
    over: RwSignal<Option<String>>,
    /// A press that may become a drag: the pointer, and where.
    press: StoredValue<Option<(i32, f64, f64)>>,
    /// A drag just ended: its click puts nobody anywhere.
    ended: StoredValue<bool>,
}

/// The column under the pointer; "" is the one of those not in any.
fn column_at(x: f64, y: f64) -> Option<String> {
    #[allow(clippy::cast_possible_truncation)]
    let el = document().element_from_point(x as f32, y as f32)?;
    el.closest("[data-column]")
        .ok()
        .flatten()?
        .get_attribute("data-column")
}

#[component]
pub fn GroupsPage(
    #[prop(into)] state: Signal<GroupsState>,
    look: Look,
    acts: Acts,
    #[prop(into)] offline: Signal<bool>,
    #[prop(into)] loaded_at: Signal<Option<String>>,
    phone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let ready = Memo::new(move |_| match state.get() {
        Load::Ready(p) => Some(p),
        _ => None,
    });
    let level = Memo::new(move |_| {
        look.level
            .get()
            .unwrap_or_else(|| ready.with(|p| p.as_ref().map_or(Level::Groups, Level::first)))
    });
    let may = Memo::new(move |_| {
        !offline.get() && ready.with(|p| p.as_ref().is_some_and(|p| p.may_edit))
    });
    let cols = Memo::new(move |_| {
        ready.with(|p| {
            p.as_ref()
                .map(|p| columns(ui.lang.get(), p, &level.get()))
                .unwrap_or_default()
        })
    });
    let out = Memo::new(move |_| {
        ready.with(|p| {
            let l = level.get();
            p.as_ref()
                .map(|p| {
                    let mut all = everyone(p, &l);
                    all.retain(|x| l.column(&x.place).is_none());
                    all
                })
                .unwrap_or_default()
        })
    });
    let drag = Drag {
        who: RwSignal::new(None),
        by: RwSignal::new((0.0, 0.0)),
        over: RwSignal::new(None),
        press: StoredValue::new(None),
        ended: StoredValue::new(false),
    };
    let place_of = move |id: &str| {
        ready.with_untracked(|p| {
            p.as_ref()?
                .people
                .iter()
                .find(|x| x.place.id == id)
                .map(|x| x.place.clone())
        })
    };
    let put = move |id: &str, to: Option<String>| {
        let Some(now) = place_of(id) else { return };
        let l = level.get_untracked();
        if l.column(&now) != to {
            acts.on_place.run(vec![l.moved(&now, to)]);
        }
    };

    let title = move || {
        let lang = ui.lang.get();
        match level.get() {
            Level::Groups => t(lang, "gr-title", None),
            Level::Teams(None) => t(lang, "gr-teams", None),
            Level::Teams(Some(g)) => {
                let name = ready.with(|p| {
                    p.as_ref()?
                        .groups
                        .iter()
                        .find(|x| x.id == g)
                        .map(|x| x.name.clone())
                });
                named(lang, "gr-teams-of", &name.unwrap_or_default())
            }
        }
    };
    let line = move || {
        let lang = ui.lang.get();
        let p = ready.get()?;
        let l = level.get();
        let (all, left) = (everyone(&p, &l).len(), out.with(Vec::len));
        let mut a = FluentArgs::new();
        a.set("name", p.name);
        a.set("n", all);
        a.set("left", left);
        let key = match (&l, cols.with(Vec::is_empty) || left == 0) {
            (Level::Groups, true) => "gr-line",
            (Level::Groups, false) => "gr-line-left",
            (Level::Teams(_), true) => "gr-team-line",
            (Level::Teams(_), false) => "gr-team-line-left",
        };
        Some(t(lang, key, Some(&a)))
    };
    let back = move || {
        view! { <IconButton icon=Icon::Back label=tr("go-back") on_click=acts.on_back /> }
    };
    let has_people = move || ready.with(|p| p.as_ref().is_some_and(|p| !p.people.is_empty()));
    let more_open = RwSignal::new(false);
    let buttons = move || {
        (may.get() && has_people() && !cols.with(Vec::is_empty)).then(|| {
            let teams = matches!(level.get(), Level::Teams(_));
            view! {
                <div class="gr-buttons">
                    <Button label=tr("gr-shuffle") busy=look.busy on_click=acts.on_shuffle />
                    {if teams {
                        view! {
                            <Button label=tr("gr-add-team") kind=ButtonKind::Quiet on_click=Callback::new(move |()| {
                                let Level::Teams(grp) = level.get_untracked() else { return };
                                look.form.show(Team { grp, ..Team::default() }, String::new());
                            }) />
                            <span class="menu-anchor">
                                <IconButton icon=Icon::More label=tr("tt-options") on_click=Callback::new(move |()| more_open.update(|o| *o = !*o)) />
                                <ChoiceMenu title=tr("tt-options") value=RwSignal::new(String::new()) open=more_open phone=phone
                                    options=Signal::derive(move || vec![("remove".to_string(), t(ui.lang.get(), "gr-remove-teams", None))])
                                    on_pick=Callback::new(move |_| look.removing.set(true)) />
                            </span>
                        }.into_any()
                    } else {
                        view! { <Button label=tr("gr-add-group") kind=ButtonKind::Quiet on_click=acts.on_add_group /> }.into_any()
                    }}
                </div>
            }
        })
    };
    let notes = move || {
        let lang = ui.lang.get();
        if let Some((key, code)) = look.failed.get() {
            let mut a = FluentArgs::new();
            a.set("code", code);
            return Some(message(
                "form-message-error",
                Icon::Alert,
                t(lang, key, Some(&a)),
            ));
        }
        let left = look.left_out.get();
        look.undo.with(Option::is_some).then(|| {
            let mut a = FluentArgs::new();
            a.set("n", left);
            let said = if left > 0 {
                t(lang, "gr-left-out", Some(&a))
            } else {
                t(lang, "gr-moved", None)
            };
            view! {
                <div class="gr-undo t-label-regular" role="status">
                    <span>{said}</span>
                    <Button label=tr("past-undo") kind=ButtonKind::Quiet on_click=acts.on_undo />
                </div>
            }
            .into_any()
        })
    };

    // One person: a click puts them in the chosen column, a drag in the one under it.
    let person = move |p: Placed, compact: bool| {
        let lang = ui.lang.get();
        let id = p.place.id.clone();
        let l = level.get();
        let (here, locked) = (l.column(&p.place), l.locked(&p.place));
        let caption = (!compact).then(|| who(lang, &p)).flatten();
        let menu_open = RwSignal::new(look.menu.with_untracked(|m| m.as_ref() == Some(&id)));
        let picked = RwSignal::new(String::new());
        let options = {
            let here = here.clone();
            Signal::derive(move || {
                let lang = ui.lang.get();
                let mut all = Vec::new();
                cols.with(|c| {
                    if let Some(mine) = c.iter().find(|c| Some(&c.id) == here.as_ref()) {
                        let key = if locked { "gr-unlock" } else { "gr-lock" };
                        all.push(("lock".to_string(), named(lang, key, &mine.short)));
                    }
                    for c in c.iter().filter(|c| Some(&c.id) != here.as_ref()) {
                        let key = if here.is_some() { "gr-move" } else { "gr-put" };
                        all.push((format!("to:{}", c.id), named(lang, key, &c.short)));
                    }
                });
                if here.is_some() {
                    let teams = matches!(level.get(), Level::Teams(_));
                    let key = if teams { "gr-out-team" } else { "gr-out" };
                    all.push(("out".to_string(), t(lang, key, None)));
                }
                all
            })
        };
        let on_pick = {
            let id = id.clone();
            Callback::new(move |what: String| match what.as_str() {
                "lock" => {
                    if let Some(now) = place_of(&id) {
                        acts.on_place
                            .run(vec![level.get_untracked().lock(&now, !locked)]);
                    }
                }
                "out" => put(&id, None),
                other => {
                    if let Some(to) = other.strip_prefix("to:") {
                        put(&id, Some(to.to_string()));
                    }
                }
            })
        };
        let (held, down, up) = (id.clone(), id.clone(), id.clone());
        let click = id.clone();
        let is_held = Memo::new(move |_| drag.who.with(|w| w.as_ref() == Some(&held)));
        let name = p.name.clone();
        view! {
            <div class="gr-person" class:gr-held=is_held
                style:transform=move || is_held.get().then(|| {
                    let (x, y) = drag.by.get();
                    format!("translate({x}px, {y}px)")
                })
                on:pointerdown=move |ev: leptos::ev::PointerEvent| {
                    // A finger scrolls; on a phone the menu and the chosen column do it.
                    if ev.button() == 0 && ev.pointer_type() == "mouse" && may.get_untracked() {
                        drag.press.set_value(Some((ev.pointer_id(), f64::from(ev.client_x()), f64::from(ev.client_y()))));
                    }
                }
                on:pointermove=move |ev: leptos::ev::PointerEvent| {
                    let Some((pointer, x0, y0)) = drag.press.get_value() else { return };
                    let (x, y) = (f64::from(ev.client_x()), f64::from(ev.client_y()));
                    if pointer != ev.pointer_id() { return; }
                    if drag.who.with_untracked(Option::is_none) {
                        if (x - x0).hypot(y - y0) < 6.0 { return; }
                        use wasm_bindgen::JsCast;
                        if let Some(el) = ev.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) {
                            let _ = el.set_pointer_capture(pointer);
                        }
                        look.menu.set(None);
                        drag.who.set(Some(down.clone()));
                    }
                    drag.by.set((x - x0, y - y0));
                    drag.over.set(column_at(x, y));
                }
                on:pointerup=move |_| {
                    drag.press.set_value(None);
                    if drag.who.with_untracked(Option::is_none) { return; }
                    drag.who.set(None);
                    drag.ended.set_value(true);
                    set_timeout(move || drag.ended.set_value(false), std::time::Duration::ZERO);
                    if let Some(to) = drag.over.get_untracked() {
                        put(&up, (!to.is_empty()).then_some(to));
                    }
                    drag.over.set(None);
                }
                on:pointercancel=move |_| { drag.press.set_value(None); drag.who.set(None); drag.over.set(None); }>
                <button type="button" class="gr-name" disabled=move || !may.get()
                    on:click=move |_| {
                        if drag.ended.get_value() { return; }
                        if let Some(to) = look.target.get_untracked() {
                            put(&click, Some(to));
                        } else {
                            menu_open.set(true);
                        }
                    }>
                    <span class="row-text">
                        <span class=if compact { "t-body" } else { "t-body-strong" } dir="auto">{name.clone()}</span>
                        {caption.map(|c| view! { <span class="row-caption t-label-regular">{c}</span> })}
                    </span>
                </button>
                {locked.then(|| view! { <span class="gr-lock" role="img" aria-label=t(lang, "gr-locked", None)><IconView icon=Icon::Lock size=18 /></span> })}
                {move || may.get().then(|| view! {
                    <span class="menu-anchor gr-more" class:gr-more-quiet=compact>
                        <IconButton icon=Icon::ChevronDown label=named(ui.lang.get(), "gr-menu", &name)
                            on_click=Callback::new(move |()| menu_open.update(|o| *o = !*o)) />
                        <ChoiceMenu title=name.clone() options=options value=picked open=menu_open phone=phone on_pick=on_pick />
                    </span>
                })}
            </div>
        }
    };
    let people_of = move |id: String, people: Vec<Placed>, compact: bool| {
        let lang = ui.lang.get();
        let whole = compact || phone || look.whole.with(|w| w.contains(&id));
        let more = if whole {
            0
        } else {
            people.len().saturating_sub(SHOWN)
        };
        let shown: Vec<Placed> = people
            .into_iter()
            .take(if whole { usize::MAX } else { SHOWN })
            .collect();
        let rows = shown.into_iter().map(|p| person(p, compact)).collect_view();
        let mut a = FluentArgs::new();
        a.set("n", more);
        let more = (more > 0).then(|| {
            view! {
                <button type="button" class="gr-link t-label" on:click=move |_| {
                    look.whole.update(|w| { w.insert(id.clone()); });
                }>{t(lang, "gr-more", Some(&a))}</button>
            }
        });
        (rows, more)
    };
    let not_in = move || {
        let lang = ui.lang.get();
        let people = out.get();
        if people.is_empty() || cols.with(Vec::is_empty) {
            return None;
        }
        let teams = matches!(level.get(), Level::Teams(_));
        let hint = may.get().then(|| {
            let target = look.target.get();
            let named_ = cols.with(|c| {
                c.iter()
                    .find(|c| Some(&c.id) == target.as_ref())
                    .map(|c| c.short.clone())
            });
            match named_ {
                Some(n) if phone => named(lang, "gr-tap-phone", &n),
                Some(n) => named(lang, "gr-tap", &n),
                None if phone && teams => t(lang, "gr-choose-team-phone", None),
                None if phone => t(lang, "gr-choose-phone", None),
                None => t(
                    lang,
                    if teams { "gr-choose-team" } else { "gr-choose" },
                    None,
                ),
            }
        });
        let (rows, more) = people_of(String::new(), people, false);
        Some(view! {
            <section class="gr-column" data-column="" class:gr-over=move || drag.over.with(|o| o.as_deref() == Some(""))>
                <h2 class="t-headline">{t(lang, if teams { "gr-none-team" } else { "gr-none" }, None)}</h2>
                {hint.map(|h| view! { <p class="gr-hint t-label-regular">{h}</p> })}
                <div class="gr-people">{rows}</div>
                {more}
            </section>
        })
    };
    let column = move |c: Column| {
        let lang = ui.lang.get();
        let teams = matches!(level.get(), Level::Teams(_));
        let id = c.id.clone();
        let (chosen, over) = {
            let (a, b) = (id.clone(), id.clone());
            (
                Memo::new(move |_| look.target.with(|t| t.as_ref() == Some(&a))),
                Memo::new(move |_| drag.over.with(|o| o.as_ref() == Some(&b))),
            )
        };
        let n = full(lang, c.people.len(), c.room_for);
        let (rows, more) = people_of(id.clone(), c.people, teams);
        let has_teams = ready.with(|p| {
            p.as_ref()
                .is_some_and(|p| p.teams_of(Some(&id)).next().is_some())
        });
        let (pick, open_teams, edit) = (id.clone(), id.clone(), id.clone());
        let heading = view! {
            <button type="button" class="gr-heading" aria-pressed=move || chosen.get().to_string() disabled=move || !may.get()
                on:click=move |_| look.target.update(|t| {
                    *t = if t.as_ref() == Some(&pick) { None } else { Some(pick.clone()) };
                })>
                <span class=if teams { "t-body-strong" } else { "t-headline" } dir="auto">{c.title}</span>
                <span class="gr-count mono t-label-regular">{n}</span>
            </button>
        };
        let split = (!teams).then(|| view! {
            <button type="button" class="gr-link t-label" on:click=move |_| look.go(Some(Level::Teams(Some(open_teams.clone()))))>
                {t(lang, if has_teams { "gr-open-teams" } else { "gr-split" }, None)}
            </button>
        });
        let edit_team = move || {
            let all = ready.get_untracked()?;
            let team = all.teams.iter().find(|x| x.id == edit)?.clone();
            let name = team_name(ui.lang.get_untracked(), &all, &team);
            look.form.show(team, name);
            Some(())
        };
        view! {
            <section class="gr-column" class:gr-team=teams data-column=id
                class:gr-chosen=move || chosen.get() class:gr-over=move || over.get()>
                {if teams {
                    view! {
                        <div class="gr-people">
                            <div class="gr-team-top">
                                {heading}
                                <button type="button" class="gr-mentor t-label-regular" disabled=move || !may.get()
                                    on:click=move |_| { edit_team(); }>{c.line}</button>
                            </div>
                            {rows}
                        </div>
                    }.into_any()
                } else {
                    view! {
                        {heading}
                        {c.line.map(|x| view! { <p class="gr-line t-label-regular" dir="auto">{x}</p> })}
                        <div class="gr-people">{rows}</div>
                        <div class="gr-under">{more}{split}</div>
                    }.into_any()
                }}
            </section>
        }
    };
    let split_sheet_open = Callback::new(move |()| {
        look.failed.set(None);
        look.splitting.set(true);
    });
    let empty = move |title: &'static str,
                      body: &'static str,
                      button: Option<(&'static str, Callback<()>)>| {
        view! {
            <StateBlock icon=Icon::People title=tr(title) body=tr(body)
                action=Box::new(move || button.map(|(label, go)| view! { <Button label=tr(label) on_click=go /> }).into_any()) />
        }
        .into_any()
    };
    // A phone's teams are a list; a team opens its sheet (83:11283).
    let phone_teams = move || {
        let lang = ui.lang.get();
        let all = ready.get()?;
        let rows = cols.get().into_iter().map(|c| {
            let team = all.teams.iter().find(|x| x.id == c.id)?.clone();
            let title = [c.title.clone(), c.line.clone().unwrap_or_default()].join(". ");
            let names = c.people.iter().map(|p| p.name.clone()).collect::<Vec<_>>()
                .join(if lang == Lang::Ar { "، " } else { ", " });
            Some(view! {
                <ListRow title=title caption=names end=RowEnd::Chevron on_click=Callback::new(move |()| {
                    if may.get_untracked() { look.form.show(team.clone(), c.title.clone()); }
                }) />
            })
        }).collect_view();
        Some(view! { <ListCard>{rows}</ListCard> })
    };
    // On a phone one column shows at a time: the one people are being put in.
    let phone_into = move || {
        let options = Signal::derive(move || {
            cols.with(|c| {
                c.iter()
                    .map(|c| SelectOption {
                        value: c.id.clone(),
                        label: c.title.clone(),
                    })
                    .collect::<Vec<_>>()
            })
        });
        let value = RwSignal::new(look.target.get_untracked().unwrap_or_default());
        Effect::new(move |_| {
            let v = value.get();
            look.target.set((!v.is_empty()).then_some(v));
        });
        view! { <Select label=tr("gr-into") options=options value=value /> }
    };
    let body = move || {
        let lang = ui.lang.get();
        match state.get() {
            Load::Loading => view! {
                <div class="gr-columns">{(0..if phone { 1 } else { 3 }).map(|_| view! {
                    <div class="gr-column">{(0..4).map(|_| view! { <SkeletonRow /> }).collect_view()}</div>
                }).collect_view()}</div>
            }.into_any(),
            Load::Error(code) => not_loaded(lang, "gr-error", code, acts.on_retry),
            Load::Ready(p) if p.people.is_empty() => empty("gr-nobody", "gr-nobody-body", Some(("gr-open-applications", acts.on_applications))),
            Load::Ready(_) if cols.with(Vec::is_empty) => {
                let go = may.get().then_some(("gr-make-teams", split_sheet_open));
                empty("gr-no-teams", "gr-no-teams-body", go)
            }
            Load::Ready(_) if phone && matches!(level.get(), Level::Teams(_)) => view! {
                {phone_teams}
                {move || (may.get() && out.with(|o| !o.is_empty())).then(phone_into)}
                {not_in}
            }.into_any(),
            Load::Ready(_) if phone => view! {
                {phone_into()}
                <div class="gr-columns">
                    {not_in}
                    {move || cols.get().into_iter().find(|c| look.target.with(|t| t.as_ref() == Some(&c.id))).map(column)}
                </div>
            }.into_any(),
            Load::Ready(_) => view! {
                <div class="gr-columns" class:gr-teams=move || matches!(level.get(), Level::Teams(_))>
                    {not_in}
                    {move || {
                        let all = cols.get().into_iter().map(column).collect_view();
                        if matches!(level.get(), Level::Teams(_)) {
                            view! { <div class="gr-grid">{all}</div> }.into_any()
                        } else {
                            all.into_any()
                        }
                    }}
                </div>
            }.into_any(),
        }
    };
    let offline_note = move || {
        (offline.get() && ready.with(Option::is_some))
            .then(|| offline_line(ui.lang.get(), loaded_at.get()))
    };
    view! {
        <div class="ct gr" class:ct-phone=phone>
            {phone.then(|| view! { <nav class="auth-nav give-nav">{back()}</nav> })}
            <div class="gr-page">
                <div class="gr-head">
                    {(!phone).then(back)}
                    <div class="gr-title">
                        <h1 class="t-large-title" dir="auto">{title}</h1>
                        {move || line().map(|l| view! { <p class="gr-line t-body">{l}</p> })}
                    </div>
                    {buttons}
                </div>
                {offline_note}
                {notes}
                {body}
            </div>
            <TeamSheet form=look.form acts=acts />
            <SplitSheet look=look acts=acts />
            <Sheet open=look.removing title=tr("gr-remove-all") body=tr("gr-remove-all-body") confirm_dialog=true
                actions=Box::new(move || view! {
                    <div class="close-actions">
                        <Button label=tr("profile-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |()| look.removing.set(false)) />
                        <Button label=tr("gr-remove-teams") kind=ButtonKind::Destructive on_click=Callback::new(move |()| {
                            look.removing.set(false);
                            acts.on_remove_teams.run(());
                        }) />
                    </div>
                }.into_any()) />
        </div>
    }
}

/// A team's name, mentor and number of people (798:539).
#[component]
fn TeamSheet(form: TeamForm, acts: Acts) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let new = move || form.team.with(|t| t.id.is_empty());
    let was = RwSignal::new(String::new());
    Effect::new(move |_| {
        if form.open.get() {
            was.set(form.name.get_untracked());
        }
    });
    let title = Signal::derive(move || {
        if new() {
            t(ui.lang.get(), "gr-add-team", None)
        } else {
            was.get()
        }
    });
    let wrong = Signal::derive(move || {
        let p = form.people.get();
        !p.trim().is_empty() && !matches!(p.trim().parse::<u32>(), Ok(1..=500))
    });
    let done = Callback::new(move |()| {
        if wrong.get_untracked() || form.busy.get_untracked() {
            return;
        }
        let mut team = form.team.get_untracked();
        let name = form.name.get_untracked().trim().to_string();
        // Its number isn't a name: left as it was, it stays a number.
        if name.is_empty() {
            team.name = None;
        } else if name != was.get_untracked() || team.id.is_empty() {
            team.name = Some(name);
        }
        team.people = form.people.get_untracked().trim().parse().unwrap_or(0);
        team.mentor = form.mentor.get_untracked();
        acts.on_save_team.run(team);
    });
    let pick = Callback::new(move |p: wameedh_supa::people::FoundPerson| {
        form.mentor.set(Some(Mentor {
            id: p.id,
            name: p.name,
        }));
    });
    view! {
        <Sheet open=form.open title=title form=true
            actions=Box::new(move || view! {
                <div class="close-actions">
                    {move || (!new()).then(|| view! {
                        <Button label=tr("gr-remove-team") kind=ButtonKind::Quiet disabled=form.busy
                            on_click=Callback::new(move |()| acts.on_remove_team.run(form.team.get_untracked().id)) />
                    })}
                    <Button label=tr("mu-done") busy=form.busy on_click=done />
                </div>
            }.into_any())>
            <div class="gr-form">
                {move || form.failed.get().map(|code| {
                    let mut a = FluentArgs::new();
                    a.set("code", code);
                    message("form-message-error", Icon::Alert, t(ui.lang.get(), "gr-not-saved", Some(&a)))
                })}
                <TextField label=tr("gr-name") value=form.name />
                {move || match form.mentor.get() {
                    Some(m) => view! {
                        <div class="apl-who">
                            <span class="row-text">
                                <span class="row-caption t-label-regular">{t(ui.lang.get(), "gr-mentor", None)}</span>
                                <span class="t-body-strong" dir="auto">{m.name}</span>
                            </span>
                            <Button label=tr("gr-other-mentor") kind=ButtonKind::Quiet on_click=Callback::new(move |()| form.mentor.set(None)) />
                        </div>
                    }.into_any(),
                    None => view! {
                        <PersonSearch finder=form.finder label=tr("gr-mentor") help=tr("np-find-help") free=Signal::stored(false)
                            on_pick=pick on_enter=Callback::new(|()| ()) open=form.open />
                    }.into_any(),
                }}
                <TextField label=tr("gr-people") value=form.people inputmode="numeric" helper=tr("gr-people-help") />
            </div>
        </Sheet>
    }
}

/// How many people in each team, then the teams are made and filled.
#[component]
fn SplitSheet(look: Look, acts: Acts) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let n = move || {
        look.per_team
            .get()
            .trim()
            .parse::<u32>()
            .ok()
            .filter(|n| (1..=500).contains(n))
    };
    view! {
        <Sheet open=look.splitting title=tr("gr-make-teams") form=true
            actions=Box::new(move || view! {
                <div class="close-actions">
                    <Button label=tr("gr-make-teams") busy=look.busy disabled=Signal::derive(move || n().is_none())
                        on_click=Callback::new(move |()| if let Some(n) = untrack(n) { acts.on_make_teams.run(n) }) />
                </div>
            }.into_any())>
            <div class="gr-form">
                <TextField label=tr("gr-per-team") value=look.per_team inputmode="numeric" />
            </div>
        </Sheet>
    }
}

/// `#groups-<state>`: Figma's groups of Embedded Systems, and group A's teams.
#[component]
pub fn GroupsPreview(state: String) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let pc = super::shell::use_pc();
    let look = Look::new();
    let teams = matches!(
        state.as_str(),
        "teams" | "team" | "newteam" | "noteams" | "split" | "remove" | "teamsreadonly"
    );
    look.level.set(Some(if teams {
        Level::Teams(Some("a".into()))
    } else {
        Level::Groups
    }));
    match state.as_str() {
        "full" | "menu" => look.target.set(Some("a".into())),
        "teams" => look.target.set(Some("t2".into())),
        "moved" => look.undo.set(Some(Vec::new())),
        "leftout" => {
            look.left_out.set(2);
            look.undo.set(Some(Vec::new()));
        }
        "notsaved" => look.failed.set(Some(("gr-not-saved", "D-503".into()))),
        "split" => look.splitting.set(true),
        "remove" => look.removing.set(true),
        _ => {}
    }
    if state == "menu" {
        look.menu.set(Some("p4".into()));
    }
    let kind = state.clone();
    let now = Signal::derive(move || match kind.as_str() {
        "loading" => Load::Loading,
        "error" => Load::Error("D-503".into()),
        k => Load::Ready(sample(ui.lang.get(), k)),
    });
    match state.as_str() {
        "team" => {
            let all = sample(ui.lang.get_untracked(), "teams");
            let team = all.teams[1].clone();
            let name = team_name(ui.lang.get_untracked(), &all, &team);
            look.form.show(team, name);
        }
        "newteam" => look.form.show(
            Team {
                grp: Some("a".into()),
                ..Team::default()
            },
            String::new(),
        ),
        _ => {}
    }
    let nothing = Callback::new(|()| ());
    let acts = Acts {
        on_place: Callback::new(|_| ()),
        on_undo: nothing,
        on_shuffle: nothing,
        on_add_group: nothing,
        on_save_team: Callback::new(|_| ()),
        on_make_teams: Callback::new(|_| ()),
        on_remove_teams: nothing,
        on_remove_team: Callback::new(|_| ()),
        on_applications: nothing,
        on_retry: nothing,
        on_back: nothing,
    };
    let offline = Signal::stored(state == "offline");
    move || {
        let phone = !pc.get();
        let screen = view! {
            <GroupsPage state=now look=look acts=acts offline=offline
                loaded_at=Signal::stored(Some("09:40".to_string())) phone=phone />
        };
        if phone {
            return screen.into_any();
        }
        view! {
            <super::shell::PcShell expanded=RwSignal::new(true)
                tools=Signal::stored(vec![super::shell::Tool::WorkshopManagement, super::shell::Tool::CheckIn])
                selected=RwSignal::new("workshop-management")>
                {screen}
            </super::shell::PcShell>
        }
        .into_any()
    }
}

fn sample(lang: Lang, state: &str) -> Places {
    let ar = lang == Lang::Ar;
    let one = |id: &str,
               en: &str,
               name_ar: &str,
               level: &str,
               class: &str,
               grp: Option<&str>,
               team: Option<&str>| Placed {
        place: Place {
            id: id.into(),
            grp: grp.map(Into::into),
            grp_locked: id == "p3",
            team: team.map(Into::into),
            team_locked: id == "p3",
        },
        person: id.into(),
        name: if ar { name_ar } else { en }.into(),
        level: Some(level.into()),
        class: (!class.is_empty()).then(|| class.into()),
    };
    let long = state == "long";
    let mut people = vec![
        one("p1", "Rania Saidi", "رانيا سعيدي", "M1", "", None, None),
        one("p2", "Sara Meziane", "سارة مزيان", "L1", "4", None, None),
        one(
            "p3",
            if long {
                "Abderrahmane Benmohamed-Bouzid El Mokrani"
            } else {
                "Amina Belkacem"
            },
            "أمينة بلقاسم",
            "L3",
            "2",
            Some("a"),
            Some("t1"),
        ),
        one(
            "p4",
            "Rayan Boudiaf",
            "ريان بوضياف",
            "L3",
            "1",
            Some("a"),
            Some("t1"),
        ),
        one(
            "p5",
            "Nour Hamidi",
            "نور حميدي",
            "L2",
            "3",
            Some("a"),
            Some("t1"),
        ),
        one(
            "p6",
            "Mahdi Haddad",
            "مهدي حداد",
            "L2",
            "2",
            Some("a"),
            Some("t2"),
        ),
        one(
            "p7",
            "Yacine Ouali",
            "ياسين والي",
            "L3",
            "1",
            Some("b"),
            None,
        ),
        one(
            "p8",
            "Karim Ait Ali",
            "كريم آيت علي",
            "L2",
            "1",
            Some("b"),
            None,
        ),
        one(
            "p9",
            "Imane Cherif",
            "إيمان شريف",
            "L1",
            "2",
            Some("b"),
            None,
        ),
        one(
            "p10",
            "Yasmine Djebbar",
            "ياسمين جبار",
            "L2",
            "",
            Some("a"),
            None,
        ),
        one(
            "p11",
            "Adel Mokrani",
            "عادل مقراني",
            "L1",
            "",
            Some("a"),
            None,
        ),
    ];
    let mut teams: Vec<Team> = [
        ("Nour Hamidi", "نور حميدي"),
        ("Rayan Boudiaf", "ريان بوضياف"),
        ("Yacine Ouali", "ياسين والي"),
        ("", ""),
    ]
    .iter()
    .enumerate()
    .map(|(i, (en, name_ar))| Team {
        id: format!("t{}", i + 1),
        grp: Some("a".into()),
        name: (long && i == 0).then(|| "Soldering and measuring instruments".into()),
        mentor: (!en.is_empty()).then(|| Mentor {
            id: format!("m{i}"),
            name: if ar { *name_ar } else { *en }.into(),
        }),
        people: if i == 3 { 4 } else { 5 },
    })
    .collect();
    let more = |n: std::ops::Range<usize>, grp: &'static str| {
        n.map(move |i| {
            one(
                &format!("x{grp}{i}"),
                &format!("Applicant {i}"),
                &format!("مترشح {i}"),
                "L2",
                "1",
                Some(grp),
                (grp == "a" && i < 8)
                    .then_some(["t2", "t2", "t3", "t3", "t3", "t4", "t4", "t4"][i % 8]),
            )
        })
    };
    people.extend(more(0..22, "a").chain(more(30..55, "b")));
    match state {
        "nobody" => people.clear(),
        "noteams" | "split" => teams.clear(),
        _ => {}
    }
    if teams.is_empty() {
        for p in &mut people {
            p.place.team = None;
        }
    }
    let title = match lang {
        Lang::En => "Embedded Systems",
        Lang::Fr => "Systèmes embarqués",
        Lang::Ar => "الأنظمة المدمجة",
    };
    let ar = |x: &'static [&'static str], y: &'static [&'static str]| {
        if lang == Lang::Ar { y } else { x }
    };
    let group = |id: &str, name: &str, room: &str, who: &[&str]| wameedh_supa::places::Group {
        id: id.into(),
        name: name.into(),
        room: Some(room.into()),
        seats: Some(30),
        instructors: who.iter().map(|x| x.to_string()).collect(),
    };
    Places {
        id: "embedded".into(),
        name: title.into(),
        may_edit: !state.ends_with("readonly"),
        groups: vec![
            group(
                "a",
                "A",
                "A103",
                ar(
                    &["Lina Kaci", "Dr. Samir Belaid"],
                    &["لينا قاسي", "د. سمير بلعيد"],
                ),
            ),
            group(
                "b",
                "B",
                "Lab B12",
                ar(&["Ayoub Bensalem"], &["أيوب بن سالم"]),
            ),
        ],
        teams,
        people,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(grp: Option<&str>, team: Option<&str>, locked: bool) -> Place {
        Place {
            id: "1".into(),
            grp: grp.map(Into::into),
            grp_locked: locked,
            team: team.map(Into::into),
            team_locked: locked,
        }
    }

    #[test]
    fn another_group_leaves_the_team_and_the_lock() {
        let p = at(Some("a"), Some("t"), true);
        assert_eq!(
            Level::Groups.moved(&p, Some("b".into())),
            at(Some("b"), None, false)
        );
        let to = Level::Teams(Some("a".into())).moved(&p, Some("u".into()));
        assert_eq!((to.grp_locked, to.team_locked), (true, false));
        assert_eq!(to.team.as_deref(), Some("u"));
        assert!(Level::Groups.locked(&p));
        assert!(
            !Level::Groups.locked(&at(None, None, true)),
            "nobody is locked in no group"
        );
    }

    #[test]
    fn a_workshop_without_groups_opens_on_its_teams() {
        assert_eq!(Level::first(&Places::default()), Level::Teams(None));
    }

    #[test]
    fn a_team_without_a_name_has_its_number() {
        let team = |id: &str, grp: &str, name: Option<&str>| Team {
            id: id.into(),
            grp: Some(grp.into()),
            name: name.map(Into::into),
            people: 5,
            ..Team::default()
        };
        let all = Places {
            teams: vec![
                team("1", "a", None),
                team("2", "b", None),
                team("3", "a", None),
                team("4", "a", Some("Soldering")),
            ],
            ..Places::default()
        };
        let second = team_name(Lang::En, &all, &all.teams[2]);
        // The number is wrapped in marks that keep it whole in Arabic.
        assert_eq!(second.replace(['\u{2068}', '\u{2069}'], ""), "Team 2");
        assert_eq!(team_name(Lang::En, &all, &all.teams[3]), "Soldering");
        let over = full(Lang::En, 6, Some(5));
        assert_eq!(over.replace(['\u{2068}', '\u{2069}'], ""), "6 of 5");
    }
}
