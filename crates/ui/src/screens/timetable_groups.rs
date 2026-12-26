//! P7.09 Timetables by level (abdallah, 25 Dec): a level with its groups and how far each is
//! filled, the window its groups are named, ordered and taken out in (the same list as the
//! profile question's), and who may change a group's timetable or a whole level's.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::contacts::Reader;
use wameedh_supa::timetables::{Editor, Group, GroupName, GroupWeek};

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, IconButton, ListCard, ListRow, RowEnd, Sheet, StateBlock, TextField,
};
use crate::i18n::{Sentences, t};
use crate::icons::{Icon, IconView};
use crate::screens::contact_form::{Picker, ShareSheet};
use crate::screens::contacts::{capital, day, joined, ltr, whole};
use crate::screens::reorder::{ReorderList, ReorderRow};
use crate::screens::timetable_sheets::Saving;
use crate::shared::leaving::{LeaveQuestion, Leaving};

/// The groups of a level that are in the profile questions, not what is left of others.
pub fn real(its: &[GroupWeek]) -> impl Iterator<Item = &GroupWeek> {
    its.iter().filter(|g| g.of.group.is_some() && !g.gone)
}

/// "4 of 6 groups filled"; "No groups yet".
pub fn level_line(lang: Lang, its: &[GroupWeek]) -> String {
    let all = real(its).count();
    if all == 0 {
        return t(lang, "tt-level-none", None);
    }
    let mut a = FluentArgs::new();
    a.set(
        "n",
        real(its).filter(|g| !g.sessions.is_empty()).count() as u32,
    );
    a.set("all", all as u32);
    t(lang, "tt-level-filled", Some(&a))
}

/// "Group 2" under its level; a group with a name keeps it; "Everyone in M2".
pub fn group_name(lang: Lang, g: &Group) -> String {
    let mut a = FluentArgs::new();
    match &g.group {
        Some(n) if n.chars().all(|c| c.is_ascii_digit()) => {
            a.set("group", n.clone());
            t(lang, "tt-group-n", Some(&a))
        }
        Some(n) => capital(n),
        None => {
            a.set("level", g.level.clone());
            t(lang, "tt-everyone-in", Some(&a))
        }
    }
}

/// "Sun 4 Oct", or that it isn't there yet.
pub fn changed_line(lang: Lang, g: &GroupWeek, today: Day) -> String {
    match &g.changed {
        Some(d) => capital(&day(lang, d, today.year)),
        None => t(lang, "tt-not-yet", None),
    }
}

/// "23 people, 7 sessions. Sun 4 Oct"; "24 people. Not added yet".
fn week_line(lang: Lang, g: &GroupWeek, today: Day) -> String {
    let when = changed_line(lang, g, today);
    if !g.sessions.is_empty() {
        return [has_line(lang, g.people, g.sessions.len() as u32), when].sentences();
    }
    match g.people {
        Some(n) => [capital(&counted(lang, "tt-people", n)), when].sentences(),
        None => when,
    }
}

fn counted(lang: Lang, key: &str, n: u32) -> String {
    let mut a = FluentArgs::new();
    a.set("n", n);
    t(lang, key, Some(&a))
}

/// "23 people, 7 sessions"; "Nobody yet, no sessions".
fn has_line(lang: Lang, people: Option<u32>, sessions: u32) -> String {
    let its = match sessions {
        0 => t(lang, "tt-no-sessions", None),
        n => counted(lang, "tt-sessions", n),
    };
    let people = people.map(|n| counted(lang, "tt-people", n));
    capital(&joined(lang, &[people.as_deref(), Some(&its)]))
}

/// A group in the window: what it was called when it opened, and what it has.
#[derive(Debug, Clone, PartialEq)]
struct Line {
    key: u32,
    was: Option<String>,
    name: String,
    people: u32,
    sessions: u32,
}

#[derive(Clone, Copy)]
pub struct GroupsForm {
    pub saving: Saving,
    pub level: RwSignal<String>,
    lines: RwSignal<Vec<Line>>,
    before: RwSignal<Vec<Line>>,
    /// The groups with people or a timetable they said to remove.
    sure: RwSignal<Vec<String>>,
    /// The one about to go, once they say so.
    asking: RwSignal<Option<Line>>,
    /// The one being named; its key.
    naming: RwSignal<Option<u32>>,
    named: RwSignal<String>,
    name_open: RwSignal<bool>,
    keys: StoredValue<u32>,
}

/// The number after the last numbered group; the first is 1.
fn next_name(lines: &[Line]) -> String {
    let last = lines
        .iter()
        .filter_map(|l| l.name.parse::<u32>().ok())
        .max();
    (last.unwrap_or(0) + 1).to_string()
}

/// Another group has this name already, whatever its capitals.
fn taken(lines: &[Line], key: u32, name: &str) -> bool {
    let name = name.trim().to_lowercase();
    lines
        .iter()
        .any(|l| l.key != key && l.name.to_lowercase() == name)
}

impl GroupsForm {
    pub fn new() -> Self {
        Self {
            saving: Saving::new(),
            level: RwSignal::new(String::new()),
            lines: RwSignal::new(Vec::new()),
            before: RwSignal::new(Vec::new()),
            sure: RwSignal::new(Vec::new()),
            asking: RwSignal::new(None),
            naming: RwSignal::new(None),
            named: RwSignal::new(String::new()),
            name_open: RwSignal::new(false),
            keys: StoredValue::new(0),
        }
    }
    fn key(&self) -> u32 {
        self.keys.update_value(|k| *k += 1);
        self.keys.get_value()
    }
    pub fn start(&self, level: &str, its: &[GroupWeek]) {
        self.level.set(level.to_string());
        let mut lines: Vec<_> = real(its)
            .map(|g| Line {
                key: self.key(),
                was: g.of.group.clone(),
                name: g.of.group.clone().unwrap_or_default(),
                people: g.people.unwrap_or(0),
                sessions: g.sessions.len() as u32,
            })
            .collect();
        self.before.set(lines.clone());
        // The first groups: one is proposed at once.
        if lines.is_empty() {
            lines.push(self.new_line(&[]));
        }
        self.lines.set(lines);
        self.sure.set(Vec::new());
        self.asking.set(None);
        self.name_open.set(false);
        self.saving.show();
    }
    fn new_line(&self, lines: &[Line]) -> Line {
        Line {
            key: self.key(),
            was: None,
            name: next_name(lines),
            people: 0,
            sessions: 0,
        }
    }
    fn changed(&self) -> bool {
        self.lines.with(|l| self.before.with(|b| l != b))
    }
    /// What is sent: the groups in order, and those surely removed.
    pub fn written(&self) -> (String, Vec<GroupName>, Vec<String>) {
        untrack(|| {
            let all = self.lines.with(|l| {
                l.iter()
                    .map(|l| GroupName {
                        was: l.was.clone(),
                        name: l.name.trim().to_string(),
                    })
                    .collect()
            });
            (self.level.get(), all, self.sure.get())
        })
    }
    fn remove(&self, line: &Line) {
        if let Some(was) = &line.was
            && line.people + line.sessions > 0
        {
            self.sure.update(|s| s.push(was.clone()));
        }
        self.lines.update(|l| l.retain(|x| x.key != line.key));
        self.asking.set(None);
    }
}

/// Who may change it, being chosen.
#[derive(Clone, Copy)]
pub struct EditorsForm {
    pub picker: Picker,
    pub of: RwSignal<Group>,
    /// Those who have the whole level: a group says so, they are changed at the level.
    pub of_level: RwSignal<Vec<Editor>>,
}

impl EditorsForm {
    pub fn new() -> Self {
        Self {
            picker: Picker::new(),
            of: RwSignal::new(Group::default()),
            of_level: RwSignal::new(Vec::new()),
        }
    }
    pub fn start(&self, of: &Group, now: Vec<Editor>) {
        let (level, own): (Vec<_>, Vec<_>) = now.into_iter().partition(|e| e.level);
        self.of.set(of.clone());
        self.of_level.set(level);
        self.picker.start(own.into_iter().map(reader).collect());
    }
}

fn reader(e: Editor) -> Reader {
    Reader {
        id: e.id,
        name: e.name,
        // The line under a name.
        title: e.username.map(|u| ltr(&format!("@{u}"))),
        ..Reader::default()
    }
}

/// A level: its groups and how far each is filled, or that it has none and how to add them.
#[component]
pub fn LevelRows(
    level: String,
    its: Vec<GroupWeek>,
    today: Day,
    /// May change the groups.
    edits: bool,
    #[prop(into)] offline: Signal<bool>,
    on_pick: Callback<GroupWeek>,
    on_groups: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let lang = ui.lang.get_untracked();
    let none = real(&its).next().is_none();
    let rows = its
        .into_iter()
        .map(|g| {
            view! {
                <ListRow title=group_name(lang, &g.of) caption=week_line(lang, &g, today) end=RowEnd::Chevron
                    on_click=Callback::new(move |_| on_pick.run(g.clone())) />
            }
        })
        .collect_view();
    let empty = none.then(|| {
        let mut a = FluentArgs::new();
        a.set("level", level);
        let body = t(lang, if edits { "tt-level-none-body" } else { "tt-level-none-read" }, Some(&a));
        let add = move || {
            view! {
                <Button label=t(ui.lang.get(), "tt-add-groups", None) disabled=offline on_click=on_groups />
            }
            .into_any()
        };
        if edits {
            view! { <StateBlock icon=Icon::People title=t(lang, "tt-level-none", None) body=body action=Box::new(add) /> }.into_any()
        } else {
            view! { <StateBlock icon=Icon::People title=t(lang, "tt-level-none", None) body=body /> }.into_any()
        }
    });
    view! { {empty} <ListCard>{rows}</ListCard> }
}

#[component]
pub fn GroupSheets(
    form: GroupsForm,
    editors: EditorsForm,
    phone: bool,
    #[prop(into)] offline: Signal<bool>,
    on_save: Callback<()>,
    on_editors: Callback<Vec<Reader>>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |id: &'static str| Signal::derive(move || t(ui.lang.get(), id, None));
    let s = form.saving;
    let changed = Memo::new(move |_| form.changed());
    let leaving = Leaving::new(s.open, changed.into(), s.going.into());
    let close = leaving.close();
    let title = Signal::derive(move || {
        let mut a = FluentArgs::new();
        a.set("level", form.level.get());
        t(ui.lang.get(), "tt-groups-of", Some(&a))
    });
    let named_as = move |lang: Lang, name: &str| {
        group_name(
            lang,
            &Group {
                level: String::new(),
                group: Some(name.to_string()),
            },
        )
    };
    let open_name = move |key: u32| {
        let name = form
            .lines
            .with_untracked(|l| l.iter().find(|l| l.key == key).map(|l| l.name.clone()));
        if let Some(name) = name {
            form.naming.set(Some(key));
            form.named.set(name);
            form.name_open.set(true);
        }
    };
    let take = Callback::new(move |i: usize| {
        let Some(line) = form.lines.with_untracked(|l| l.get(i).cloned()) else {
            return;
        };
        if line.people + line.sessions > 0 {
            form.asking.set(Some(line));
            // It is above the groups: a long list may have scrolled it away.
            request_animation_frame(|| {
                if let Ok(Some(e)) = document().query_selector("dialog[open] .tg-asks") {
                    e.scroll_into_view_with_bool(false);
                }
            });
        } else {
            form.remove(&line);
        }
    });
    let rows = move || {
        let lang = ui.lang.get();
        let lines = form.lines.get();
        let names: Vec<_> = lines.iter().map(|l| named_as(lang, &l.name)).collect();
        let rows = lines
            .iter()
            .zip(&names)
            .map(|(l, name)| ReorderRow {
                key: l.key.to_string(),
                label: name.clone(),
                caption: match (l.people + l.sessions, &l.was) {
                    (0, None) => t(lang, "tt-group-new", None),
                    _ => has_line(lang, Some(l.people), l.sessions),
                },
                lock: false,
            })
            .collect::<Vec<_>>();
        let more = Callback::new(move |i: usize| {
            let mut a = FluentArgs::new();
            a.set("name", names.get(i).cloned().unwrap_or_default());
            view! {
                <IconButton icon=Icon::Close label=t(lang, "tt-remove-group", Some(&a))
                    on_click=Callback::new(move |_| take.run(i)) />
            }
            .into_any()
        });
        view! {
            <ReorderList rows=rows more=more
                on_open=Callback::new(move |k: String| if let Ok(k) = k.parse() { open_name(k) })
                on_move=Callback::new(move |(from, gap): (usize, usize)| form.lines.update(|l| {
                    if from < l.len() {
                        let line = l.remove(from);
                        let to = if gap > from { gap - 1 } else { gap };
                        l.insert(to.min(l.len()), line);
                    }
                })) />
        }
    };
    // Asked in the window itself: what goes with it.
    let asks = move || {
        let line = form.asking.get()?;
        let lang = ui.lang.get();
        let mut a = FluentArgs::new();
        a.set("name", named_as(lang, &line.name));
        a.set("people", counted(lang, "tt-people", line.people));
        a.set("sessions", counted(lang, "tt-sessions", line.sessions));
        let key = match (line.people, line.sessions) {
            (_, 0) => "tt-remove-people",
            (0, _) => "tt-remove-sessions",
            _ => "tt-remove-both",
        };
        let gone = line.clone();
        Some(view! {
            <div class="form-message t-label-regular tg-asks" role="alert">
                <IconView icon=Icon::Alert size=18 />
                <span>
                    {t(lang, key, Some(&a))} " "
                    <button type="button" class="link-button t-label" on:click=move |_| form.remove(&gone)>{t(lang, "tt-remove-it", None)}</button>
                    " "
                    <button type="button" class="link-button t-label" on:click=move |_| form.asking.set(None)>{t(lang, "tt-keep-it", None)}</button>
                </span>
            </div>
        })
    };
    let failed = move || {
        let code = s.failed.get()?;
        let lang = ui.lang.get();
        let said = match code.as_str() {
            // Someone changed the groups meanwhile, or people joined one that goes.
            "D-409" | "W-404" => t(lang, "tt-groups-moved", None),
            _ => {
                let mut a = FluentArgs::new();
                a.set("code", whole(&code));
                t(lang, "tt-not-saved", Some(&a))
            }
        };
        Some(view! {
            <p class="form-message form-message-error t-label-regular" role="alert">
                <IconView icon=Icon::Alert size=18 />
                <span>{said}</span>
            </p>
        })
    };
    let go = Callback::new(move |_: ()| {
        if changed.get_untracked() {
            on_save.run(());
        } else {
            s.open.set(false);
        }
    });
    let actions = move || {
        let save =
            view! { <Button label=tr("profile-save") busy=s.going disabled=offline on_click=go /> };
        if phone {
            view! { <span class="ct-wide-action tt-ends">{save}</span> }.into_any()
        } else {
            view! {
                <Button label=tr("profile-cancel") kind=ButtonKind::Quiet disabled=s.going on_click=close />
                {save}
            }
            .into_any()
        }
    };

    let wrong = Signal::derive(move || {
        let name = form.named.get();
        let key = form.naming.get().unwrap_or(0);
        let lang = ui.lang.get();
        if name.trim().is_empty() {
            Some(t(lang, "tt-no-name", None))
        } else if form.lines.with(|l| taken(l, key, &name)) {
            Some(t(lang, "tt-name-taken", None))
        } else if name.trim().chars().count() > 40 || name.contains('\\') {
            Some(t(lang, "tt-name-long", None))
        } else {
            None
        }
    });
    let name_go = Callback::new(move |_: ()| {
        if wrong.with_untracked(Option::is_some) {
            return;
        }
        let (key, name) = (form.naming.get_untracked(), form.named.get_untracked());
        form.lines.update(|l| {
            if let Some(l) = l.iter_mut().find(|l| Some(l.key) == key) {
                l.name = name.trim().to_string();
            }
        });
        form.name_open.set(false);
    });
    let name_actions = move || {
        let save = view! { <Button label=tr("mu-done") on_click=name_go /> };
        if phone {
            view! { <span class="ct-wide-action tt-ends">{save}</span> }.into_any()
        } else {
            view! {
                <Button label=tr("profile-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |_| form.name_open.set(false)) />
                {save}
            }
            .into_any()
        }
    };

    // Those of the whole level, in a line: they are taken off there, not here.
    let from_level = Signal::derive(move || {
        let names = editors
            .of_level
            .with(|l| l.iter().map(|e| e.name.clone()).collect::<Vec<_>>());
        let lang = ui.lang.get();
        let of = editors.of.get();
        let mut a = FluentArgs::new();
        a.set("level", of.level.clone());
        if names.is_empty() {
            let key = if of.group.is_some() {
                "tt-who-group"
            } else {
                "tt-who-level"
            };
            a.set("name", crate::screens::timetables::place(lang, &of));
            return Some(t(lang, key, Some(&a)));
        }
        let comma = if lang == Lang::Ar { "، " } else { ", " };
        a.set("names", names.join(comma));
        Some(t(lang, "tt-who-inherited", Some(&a)))
    });
    view! {
        <Sheet open=s.open title=title form=true wide=true on_close=close actions=Box::new(actions)>
            <div class="ct-sheet tt-form tg-form" inert=s.going>
                {failed}
                <p class="tt-says t-body">{tr("tt-groups-same")}</p>
                {asks}
                {rows}
                <div class="tg-add">
                    <Button label=tr("tt-add-group") kind=ButtonKind::Secondary
                        on_click=Callback::new(move |_| {
                            let new = form.lines.with_untracked(|l| form.new_line(l));
                            form.lines.update(|l| l.push(new));
                        }) />
                </div>
            </div>
        </Sheet>
        <Sheet open=form.name_open title=tr("tt-group-name") form=true wide=true actions=Box::new(name_actions)>
            <div class="ct-sheet tt-form">
                <TextField label=tr("tt-name-must") value=form.named error=wrong autocomplete="off" />
            </div>
        </Sheet>
        <LeaveQuestion leaving=leaving title=tr("tt-groups-leave") stay=tr("tt-groups-stay") />
        <ShareSheet picker=editors.picker titles=Signal::stored(Vec::new()) on_done=on_editors heading="tt-who-changes"
            note=from_level not_done="tt-not-saved" />
    }
}

/// The sample windows of the debug page.
pub fn show_sample(
    form: GroupsForm,
    editors: EditorsForm,
    lang: Lang,
    its: &[GroupWeek],
    state: &str,
) {
    let person = |n: u8, name: &str, level: bool| Editor {
        id: format!("p{n}"),
        name: name.into(),
        username: Some(
            if n == 1 {
                "amina.belkacem"
            } else {
                "yacine.haddad"
            }
            .into(),
        ),
        level,
    };
    let (amina, yacine) = match lang {
        Lang::Ar => ("أمينة بلقاسم", "ياسين حداد"),
        _ => ("Amina Belkacem", "Yacine Haddad"),
    };
    match state {
        "groups" => form.start("L1", its),
        "groupsfirst" => form.start("L2", &[]),
        "groupsremove" => {
            form.start("L1", its);
            form.asking
                .set(form.lines.with_untracked(|l| l.get(1).cloned()));
        }
        "groupsnotsaved" => {
            form.start("L1", its);
            form.saving.failed.set(Some("D-500".into()));
        }
        "groupname" | "grouptaken" => {
            form.start("L1", its);
            form.naming
                .set(form.lines.with_untracked(|l| l.get(2).map(|l| l.key)));
            form.named.set(if state == "grouptaken" {
                "2".into()
            } else {
                "3".into()
            });
            form.name_open.set(true);
        }
        "editors" => editors.start(
            &Group {
                level: "L1".into(),
                group: Some("2".into()),
            },
            vec![person(1, amina, false), person(2, yacine, true)],
        ),
        "editorslevel" => editors.start(
            &Group {
                level: "L1".into(),
                group: None,
            },
            vec![person(2, yacine, false)],
        ),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn week(group: Option<&str>, people: u32) -> GroupWeek {
        GroupWeek {
            of: Group {
                level: "L1".into(),
                group: group.map(String::from),
            },
            people: Some(people),
            ..GroupWeek::default()
        }
    }

    #[test]
    fn a_level_says_how_far_its_groups_are() {
        assert_eq!(level_line(Lang::En, &[week(None, 0)]), "No groups yet");
        let mut full = week(Some("1"), 0);
        full.sessions.push(Default::default());
        let gone = GroupWeek {
            gone: true,
            ..week(Some("9"), 0)
        };
        let said = level_line(Lang::En, &[full, week(Some("2"), 0), gone]);
        assert_eq!(
            said.replace(['\u{2068}', '\u{2069}'], ""),
            "1 of 2 groups filled"
        );
    }

    #[test]
    fn the_groups_are_sent_as_the_window_has_them() {
        Owner::new().set();
        let form = GroupsForm::new();
        form.start("L1", &[week(Some("1"), 4), week(Some("2"), 0)]);
        assert!(!form.changed());
        let first = form.lines.with_untracked(|l| l[0].clone());
        form.remove(&first);
        let new = form.lines.with_untracked(|l| form.new_line(l));
        assert_eq!(new.name, "3");
        form.lines.update(|l| l.push(new));
        assert!(form.changed());
        let (level, all, sure) = form.written();
        assert_eq!((level.as_str(), sure), ("L1", vec!["1".to_string()]));
        assert_eq!(all[0].was.as_deref(), Some("2"));
        assert_eq!((all[1].was.clone(), all[1].name.as_str()), (None, "3"));
        // One with nobody and nothing needs no being sure of.
        let second = form.lines.with_untracked(|l| l[0].clone());
        form.remove(&second);
        assert_eq!(form.written().2.len(), 1);
        assert!(form.lines.with_untracked(|l| taken(l, 0, " 3 ")));
    }

    #[test]
    fn a_level_without_groups_starts_with_one() {
        Owner::new().set();
        let form = GroupsForm::new();
        form.start("L3", &[week(None, 0)]);
        assert_eq!(
            form.written().1,
            vec![GroupName {
                was: None,
                name: "1".into()
            }]
        );
        assert!(form.changed());
    }
}
