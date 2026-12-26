//! P7.10 One's own subjects (abdallah, 25 Dec): one of their group's leaves their week for
//! good, and one of another group or level comes into it, for who repeats a subject. Only
//! their own week changes, and everything can be put back.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::schedule::{AddedSubject, OutSubject, ScheduleWeek, Subject};
use wameedh_supa::timetables::{Class, Group, GroupWeek, Weeks};

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, Select, SelectOption, Sheet, SkeletonRow};
use crate::i18n::{Sentences, t};
use crate::icons::{Icon, IconView};
use crate::screens::contacts::{joined, not_loaded, whole};
use crate::screens::timetable_groups::group_name;
use crate::screens::timetable_sheets::{Saving, failure};
use crate::screens::timetables::{day_name, kind_word, place};
use crate::shared::load::Load;

#[derive(Clone, Copy)]
pub struct SubjectsForm {
    /// The window that adds some.
    pub saving: Saving,
    pub groups: RwSignal<Load<Vec<GroupWeek>>>,
    level: RwSignal<String>,
    /// Its place among the level's groups.
    group: RwSignal<String>,
    ticked: RwSignal<Vec<Subject>>,
    /// What they changed: open, and the one being put back.
    pub list: RwSignal<bool>,
    pub going: RwSignal<Option<String>>,
    pub failed: RwSignal<Option<String>>,
}

/// What just left their week, and how it comes back.
#[derive(Debug, Clone, PartialEq)]
pub enum Took {
    /// One of their group's: by the id it was taken out with.
    Out(OutSubject),
    /// One they had added.
    Added(AddedSubject),
}

impl Took {
    pub fn name(&self, lang: Lang) -> String {
        match self {
            Took::Out(o) => o.subject.clone(),
            Took::Added(a) => subject_name(lang, &a.subject, a.kind),
        }
    }
}

/// "Maths 2, lecture".
pub fn subject_name(
    lang: Lang,
    subject: &str,
    kind: Option<wameedh_supa::timetables::Kind>,
) -> String {
    let kind = kind.map(|k| {
        let word = kind_word(lang, k);
        // French says TD and TP, always in capitals.
        if lang == Lang::Ar || word == word.to_uppercase() {
            word
        } else {
            word.to_lowercase()
        }
    });
    joined(lang, &[Some(subject), kind.as_deref()])
}

impl SubjectsForm {
    pub fn new() -> Self {
        Self {
            saving: Saving::new(),
            groups: RwSignal::new(Load::Loading),
            level: RwSignal::new(String::new()),
            group: RwSignal::new(String::new()),
            ticked: RwSignal::new(Vec::new()),
            list: RwSignal::new(false),
            going: RwSignal::new(None),
            failed: RwSignal::new(None),
        }
    }
    pub fn start(&self) {
        self.ticked.set(Vec::new());
        self.saving.show();
    }
    pub fn clear(&self) {
        self.saving.done(None);
        self.groups.set(Load::Loading);
        self.level.set(String::new());
        self.group.set(String::new());
        self.list.set(false);
        self.going.set(None);
        self.failed.set(None);
    }
    /// The group chosen, and what of it is ticked.
    pub fn written(&self) -> (Group, Vec<Subject>) {
        untrack(|| {
            let of = self.groups.with(|g| match g {
                Load::Ready(all) => {
                    chosen(all, &self.level.get(), &self.group.get()).map(|g| g.of.clone())
                }
                _ => None,
            });
            (of.unwrap_or_default(), self.ticked.get())
        })
    }
}

fn of_level<'a>(all: &'a [GroupWeek], level: &str) -> Vec<&'a GroupWeek> {
    all.iter().filter(|g| g.of.level == level).collect()
}

fn chosen<'a>(all: &'a [GroupWeek], level: &str, group: &str) -> Option<&'a GroupWeek> {
    of_level(all, level)
        .into_iter()
        .find(|g| g.of.group.as_deref().unwrap_or_default() == group)
}

/// Where a level opens: its first group with something, or its first. A level nobody has opens
/// the first with something of them all.
fn first_of<'a>(all: &'a [GroupWeek], level: &str) -> Option<&'a GroupWeek> {
    let its = of_level(all, level);
    let filled = |g: &&'a GroupWeek| !g.sessions.is_empty();
    its.iter()
        .copied()
        .find(filled)
        .or(its.first().copied())
        .or_else(|| all.iter().find(filled))
        .or(all.first())
}

/// The groups to choose from: all but one's own.
fn others(all: &[GroupWeek], mine: &Group) -> Vec<GroupWeek> {
    all.iter().filter(|g| g.of != *mine).cloned().collect()
}

/// A group's subjects, each lecture, tutorial and lab with its times.
fn subjects(g: &GroupWeek) -> Vec<(Subject, Vec<Class>)> {
    let mut all: Vec<(Subject, Vec<Class>)> = Vec::new();
    for c in &g.sessions {
        let s = Subject {
            subject: c.subject.clone(),
            kind: c.kind,
        };
        match all.iter_mut().find(|(x, _)| *x == s) {
            Some((_, its)) => its.push(c.clone()),
            None => all.push((s, vec![c.clone()])),
        }
    }
    // An accent doesn't move a subject: Électronique is beside Embedded.
    let plain = |c: char| match c {
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'à' | 'â' => 'a',
        'î' | 'ï' => 'i',
        'ô' => 'o',
        'ù' | 'û' => 'u',
        'ç' => 'c',
        c => c,
    };
    all.sort_by_cached_key(|(s, _)| {
        let name = s.subject.to_lowercase();
        name.chars().map(plain).collect::<String>()
    });
    all
}

/// The classes of one's week as it is every week: their group's without those taken out, and
/// those they added.
fn my_classes(all: &[GroupWeek], w: &ScheduleWeek) -> Vec<Class> {
    let own = Group {
        level: w.level.clone().unwrap_or_default(),
        group: w.group.clone(),
    };
    let own = all
        .iter()
        .filter(|g| g.of == own)
        .flat_map(|g| &g.sessions)
        .filter(|c| !w.out.iter().any(|o| o.subject == c.subject));
    let added = w.added.iter().flat_map(|a| {
        all.iter()
            .filter(|g| g.of.level == a.level && g.of.group == a.group)
            .flat_map(|g| &g.sessions)
            .filter(|c| c.subject == a.subject && c.kind == a.kind)
    });
    own.chain(added).cloned().collect()
}

/// The subjects of one's week at the same time as these classes.
fn meets(classes: &[Class], mine: &[Class]) -> Vec<String> {
    let mut all: Vec<String> = Vec::new();
    for c in classes {
        for m in mine {
            let weeks = c.weeks == m.weeks || c.weeks == Weeks::Every || m.weeks == Weeks::Every;
            if weeks
                && c.day == m.day
                && c.from < m.to
                && m.from < c.to
                && !all.contains(&m.subject)
            {
                all.push(m.subject.clone());
            }
        }
    }
    all
}

/// "Tue 13:00 to 14:30. At the same time as Maths 3".
fn times_line(lang: Lang, classes: &[Class], mine: &[Class]) -> String {
    let when: Vec<String> = classes
        .iter()
        .map(|c| {
            let mut a = FluentArgs::new();
            a.set("from", c.from.clone());
            a.set("to", c.to.clone());
            let time = format!(
                "{} {}",
                day_name(lang, c.day),
                t(lang, "tt-from-to", Some(&a))
            );
            let weeks = match c.weeks {
                Weeks::Every => None,
                Weeks::Odd => Some(t(lang, "tt-in-odd", None)),
                Weeks::Even => Some(t(lang, "tt-in-even", None)),
            };
            joined(lang, &[Some(&time), weeks.as_deref()])
        })
        .collect();
    let comma = if lang == Lang::Ar { "، " } else { ", " };
    let when = when.join(comma);
    let same = meets(classes, mine);
    if same.is_empty() {
        return when;
    }
    let mut a = FluentArgs::new();
    a.set("names", same.join(comma));
    [when, t(lang, "sch-meets", Some(&a))].sentences()
}

#[derive(Clone, Copy)]
pub struct SubjectActs {
    /// Opens the window, reading every group's subjects.
    pub on_open: Callback<()>,
    pub on_add: Callback<()>,
    /// Out of their week for good.
    pub on_take: Callback<Took>,
    /// Puts one back, or takes an added one away, from the list.
    pub on_undo: Callback<Took>,
    /// Undo, right after.
    pub on_back: Callback<Took>,
}

#[component]
pub fn SubjectSheets(
    form: SubjectsForm,
    acts: SubjectActs,
    #[prop(into)] week: Signal<Option<ScheduleWeek>>,
    phone: bool,
    #[prop(into)] offline: Signal<bool>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |id: &'static str| Signal::derive(move || t(ui.lang.get(), id, None));
    let mine = Memo::new(move |_| {
        week.with(|w| {
            let w = w.as_ref();
            Group {
                level: w.and_then(|w| w.level.clone()).unwrap_or_default(),
                group: w.and_then(|w| w.group.clone()),
            }
        })
    });
    let all = Memo::new(move |_| match form.groups.get() {
        Load::Ready(g) => others(&g, &mine.get()),
        _ => Vec::new(),
    });
    // The first group with something, until one is chosen.
    Effect::new(move |_| {
        all.with(|all| {
            let there = form
                .level
                .with(|l| form.group.with(|g| chosen(all, l, g).is_some()));
            let first = || form.level.with(|l| first_of(all, l));
            if !there && let Some(g) = first() {
                form.level.set(g.of.level.clone());
                form.group.set(g.of.group.clone().unwrap_or_default());
            }
        });
    });
    // Another level: its first group. Another group: nothing of the last one stays ticked.
    Effect::new(move |was: Option<(String, String)>| {
        let now = (form.level.get(), form.group.get());
        if was.is_some_and(|w| w != now) {
            form.ticked.set(Vec::new());
        }
        now
    });
    let levels = Signal::derive(move || {
        let mut out: Vec<SelectOption> = Vec::new();
        all.with(|all| {
            for g in all {
                if !out.iter().any(|o| o.value == g.of.level) {
                    out.push(SelectOption {
                        value: g.of.level.clone(),
                        label: g.of.level.clone(),
                    });
                }
            }
        });
        out
    });
    let groups = Signal::derive(move || {
        let lang = ui.lang.get();
        all.with(|all| {
            of_level(all, &form.level.get())
                .into_iter()
                .map(|g| SelectOption {
                    value: g.of.group.clone().unwrap_or_default(),
                    label: group_name(lang, &g.of),
                })
                .collect::<Vec<_>>()
        })
    });
    let list = move || {
        let lang = ui.lang.get();
        let w = week.get().unwrap_or_default();
        let (g, my) = form.groups.with(|g| match g {
            Load::Ready(g) => (
                chosen(g, &form.level.get(), &form.group.get()).cloned(),
                my_classes(g, &w),
            ),
            _ => (None, Vec::new()),
        });
        let g = g?;
        let has = |s: &Subject| {
            w.added.iter().any(|a| {
                a.level == g.of.level
                    && a.group == g.of.group
                    && a.subject == s.subject
                    && a.kind == s.kind
            })
        };
        let its: Vec<_> = subjects(&g).into_iter().filter(|(s, _)| !has(s)).collect();
        if its.is_empty() {
            let mut a = FluentArgs::new();
            a.set("name", place(lang, &g.of));
            let key = if g.sessions.is_empty() {
                "sch-not-yet"
            } else {
                "sch-all-added"
            };
            return Some(
                view! { <p class="tt-says t-body" role="status">{t(lang, key, Some(&a))}</p> }
                    .into_any(),
            );
        }
        let rows = its
            .into_iter()
            .map(|(s, classes)| {
                let (of, name) = (s.clone(), subject_name(lang, &s.subject, s.kind));
                let on = Signal::derive(move || form.ticked.with(|l| l.contains(&of)));
                view! {
                    <button type="button" role="checkbox" class="ct-tick" aria-checked=move || on.get().to_string()
                        on:click=move |_| form.ticked.update(|l| match l.iter().position(|x| *x == s) {
                            Some(i) => { l.remove(i); }
                            None => l.push(s.clone()),
                        })>
                        <span class="row-text">
                            <span class="t-body" dir="auto">{name}</span>
                            <span class="t-caption ct-tick-under">{times_line(lang, &classes, &my)}</span>
                        </span>
                        <span class="check-box ct-box" class:ct-box-on=on aria-hidden="true">
                            {move || on.get().then(|| view! { <IconView icon=Icon::Check size=18 /> })}
                        </span>
                    </button>
                }
            })
            .collect_view();
        Some(view! { <div class="ct-ticks os-rows">{rows}</div> }.into_any())
    };
    let s = form.saving;
    let nothing = Signal::derive(move || offline.get() || form.ticked.with(Vec::is_empty));
    let actions = move || {
        let add = view! { <Button label=tr("ct-add") busy=s.going disabled=nothing on_click=acts.on_add /> };
        if phone {
            view! { <span class="ct-wide-action tt-ends">{add}</span> }.into_any()
        } else {
            view! {
                <Button label=tr("profile-cancel") kind=ButtonKind::Quiet disabled=s.going
                    on_click=Callback::new(move |_| s.open.set(false)) />
                {add}
            }
            .into_any()
        }
    };
    let body = move || match form.groups.get() {
        Load::Error(code) => not_loaded(ui.lang.get(), "sch-subjects-error", code, acts.on_open),
        Load::Loading => view! {
            <div class="ct-loading" role="status" aria-label=tr("sch-subjects-loading")>
                {(0..4).map(|_| view! { <SkeletonRow /> }).collect_view()}
            </div>
        }
        .into_any(),
        Load::Ready(_) => view! {
            <div class="tt-two">
                <Select label=tr("sch-level") options=levels value=form.level />
                <Select label=tr("sch-group") options=groups value=form.group />
            </div>
            {list}
        }
        .into_any(),
    };

    let changes = Memo::new(move |_| {
        week.with(|w| {
            let w = w.as_ref()?;
            let out = w.out.iter().cloned().map(Took::Out);
            let added = w.added.iter().cloned().map(Took::Added);
            Some(out.chain(added).collect::<Vec<_>>())
        })
        .unwrap_or_default()
    });
    // The last one put back: nothing is left to look at.
    Effect::new(move |_| {
        if changes.with(Vec::is_empty) && form.list.get_untracked() {
            form.list.set(false);
        }
    });
    let changed_rows = move || {
        let lang = ui.lang.get();
        changes
            .get()
            .into_iter()
            .map(|c| {
                let (line, word, id) = match &c {
                    Took::Out(o) => (t(lang, "sch-is-out", None), "sch-put-back", o.id.clone()),
                    Took::Added(a) => {
                        let of = Group {
                            level: a.level.clone(),
                            group: a.group.clone(),
                        };
                        let mut x = FluentArgs::new();
                        x.set("name", place(lang, &of));
                        (
                            t(lang, "sch-is-from", Some(&x)),
                            "sch-take-out",
                            a.id.clone(),
                        )
                    }
                };
                let name = c.name(lang);
                let mine =
                    Signal::derive(move || form.going.with(|g| g.as_deref() == Some(id.as_str())));
                let stop =
                    Signal::derive(move || offline.get() || form.going.with(Option::is_some));
                view! {
                    <div class="os-row">
                        <span class="row-text">
                            <span class="t-body" dir="auto">{name}</span>
                            <span class="t-caption ct-tick-under">{line}</span>
                        </span>
                        <Button label=tr(word) kind=ButtonKind::Quiet busy=mine disabled=stop
                            on_click=Callback::new(move |_| acts.on_undo.run(c.clone())) />
                    </div>
                }
            })
            .collect_view()
    };
    let list_failed = move || {
        let mut a = FluentArgs::new();
        a.set("code", whole(&form.failed.get()?));
        Some(view! {
            <p class="form-message form-message-error t-label-regular" role="alert">
                <IconView icon=Icon::Alert size=18 />
                <span>{t(ui.lang.get(), "sch-not-changed", Some(&a))}</span>
            </p>
        })
    };
    view! {
        <Sheet open=s.open title=tr("sch-add-subject") form=true wide=true actions=Box::new(actions)>
            <div class="ct-sheet tt-form">
                {move || failure(ui.lang.get(), s.failed.get())}
                <p class="tt-says t-body">{tr("sch-add-subject-body")}</p>
                {body}
            </div>
        </Sheet>
        <Sheet open=form.list title=tr("sch-changed") form=true wide=true
            actions=Box::new(move || view! {
                <span class="ct-wide-action">
                    <Button label=tr("mu-done") on_click=Callback::new(move |_| form.list.set(false)) />
                </span>
            }.into_any())>
            <div class="ct-sheet tt-form">
                {list_failed}
                <div class="os-list">{changed_rows}</div>
            </div>
        </Sheet>
    }
}

/// Every group's subjects, for the debug page (1200:213763).
#[cfg(any(debug_assertions, test))]
pub fn sample_groups(lang: Lang) -> Vec<GroupWeek> {
    use wameedh_supa::timetables::Kind;
    let class = |day, from: &str, to: &str, words: [&str; 3], kind, weeks| Class {
        id: format!("{day}{from}"),
        day,
        from: from.into(),
        to: to.into(),
        subject: words[match lang {
            Lang::En => 0,
            Lang::Fr => 1,
            Lang::Ar => 2,
        }]
        .into(),
        kind: Some(kind),
        weeks,
        ..Class::default()
    };
    let week = |level: &str, group: &str, sessions| GroupWeek {
        of: Group {
            level: level.into(),
            group: Some(group.into()),
        },
        sessions,
        ..GroupWeek::default()
    };
    let magnets = ["Electromagnetism", "Électromagnétisme", "الكهرومغناطيسية"];
    vec![
        week(
            "L2",
            "1",
            vec![
                class(1, "13:00", "14:30", magnets, Kind::Lecture, Weeks::Every),
                class(3, "13:00", "14:30", magnets, Kind::Tutorial, Weeks::Every),
                class(
                    2,
                    "08:00",
                    "09:30",
                    ["Maths 2", "Maths 2", "رياضيات 2"],
                    Kind::Lecture,
                    Weeks::Every,
                ),
                class(
                    4,
                    "13:00",
                    "16:00",
                    ["Physics", "Physique", "الفيزياء"],
                    Kind::Lab,
                    Weeks::Odd,
                ),
            ],
        ),
        week("L2", "2", Vec::new()),
        week(
            "L3",
            "2",
            vec![
                class(
                    3,
                    "13:00",
                    "14:30",
                    ["Maths 3", "Maths 3", "رياضيات 3"],
                    Kind::Lecture,
                    Weeks::Every,
                ),
                class(
                    2,
                    "08:00",
                    "11:00",
                    [
                        "Digital electronics",
                        "Électronique numérique",
                        "الإلكترونيك الرقمي",
                    ],
                    Kind::Lab,
                    Weeks::Every,
                ),
            ],
        ),
    ]
}

#[cfg(debug_assertions)]
impl SubjectsForm {
    /// Debug addresses: the window with two ticked, the empty group, not saved.
    pub fn show(&self, lang: Lang, state: &str) {
        self.groups.set(match state {
            "subjectloading" => Load::Loading,
            "subjecterror" => Load::Error("D-503".into()),
            _ => Load::Ready(sample_groups(lang)),
        });
        self.start();
        let first = chosen(&sample_groups(lang), "L2", "1")
            .map(subjects)
            .unwrap_or_default();
        self.level.set("L2".into());
        self.group
            .set(if state == "subjectnone" { "2" } else { "1" }.into());
        let this = *self;
        set_timeout(
            move || {
                if state_has_ticks(&this) {
                    this.ticked
                        .set(first.into_iter().take(2).map(|x| x.0).collect());
                }
            },
            std::time::Duration::from_millis(100),
        );
        if state == "subjectnotsaved" {
            self.saving.failed.set(Some("D-500".into()));
        }
    }
}

#[cfg(debug_assertions)]
fn state_has_ticks(form: &SubjectsForm) -> bool {
    form.group.with_untracked(|g| g == "1")
        && form.groups.with_untracked(|g| matches!(g, Load::Ready(_)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use wameedh_supa::timetables::Kind;

    #[test]
    fn a_subject_is_offered_by_its_kind_with_what_it_meets() {
        let all = sample_groups(Lang::En);
        let l2 = subjects(&all[0]);
        let names: Vec<_> = l2
            .iter()
            .map(|(s, _)| subject_name(Lang::En, &s.subject, s.kind))
            .collect();
        assert_eq!(
            names,
            [
                "Electromagnetism, lecture",
                "Electromagnetism, tutorial",
                "Maths 2, lecture",
                "Physics, lab"
            ]
        );
        let fr: Vec<_> = subjects(&sample_groups(Lang::Fr)[0])
            .iter()
            .map(|(s, _)| subject_name(Lang::Fr, &s.subject, s.kind))
            .collect();
        assert_eq!(
            fr,
            [
                "Électromagnétisme, cours",
                "Électromagnétisme, TD",
                "Maths 2, cours",
                "Physique, TP"
            ]
        );
        let mut w = ScheduleWeek {
            level: Some("L3".into()),
            group: Some("2".into()),
            ..ScheduleWeek::default()
        };
        let said = |w: &ScheduleWeek| {
            times_line(Lang::En, &l2[1].1, &my_classes(&all, w))
                .replace(['\u{2068}', '\u{2069}'], "")
        };
        assert_eq!(said(&w), "Tue 13:00 to 14:30. At the same time as Maths 3");
        // One they took out isn't in the way any more; one they added is.
        w.out = vec![OutSubject {
            id: "a".into(),
            subject: "Maths 3".into(),
        }];
        assert_eq!(said(&w), "Tue 13:00 to 14:30");
        w.added = vec![AddedSubject {
            level: "L2".into(),
            group: Some("1".into()),
            subject: "Physics".into(),
            kind: Some(Kind::Lab),
            ..AddedSubject::default()
        }];
        assert_eq!(my_classes(&all, &w).len(), 2);
        let mine = Group {
            level: "L3".into(),
            group: Some("2".into()),
        };
        assert_eq!(others(&all, &mine).len(), 2);
    }

    #[test]
    fn another_level_opens_one_of_its_own_groups() {
        let at = |level: &str, group: Option<&str>, n: usize| GroupWeek {
            of: Group {
                level: level.into(),
                group: group.map(Into::into),
            },
            sessions: vec![Class::default(); n],
            ..GroupWeek::default()
        };
        let all = [
            at("L1", Some("1"), 2),
            at("L2", Some("A"), 0),
            at("L2", Some("B"), 1),
            at("M1", None, 0),
        ];
        let of = |l: &str| first_of(&all, l).map(|g| (g.of.level.as_str(), g.of.group.as_deref()));
        assert_eq!(of("L2"), Some(("L2", Some("B"))));
        assert_eq!(of("M1"), Some(("M1", None)));
        assert_eq!(of(""), Some(("L1", Some("1"))));
        assert_eq!(first_of(&[], "L1"), None);
    }

    #[test]
    fn odd_and_even_weeks_don_t_meet() {
        let at = |weeks| Class {
            day: 1,
            from: "08:00".into(),
            to: "09:00".into(),
            subject: "A".into(),
            weeks,
            ..Class::default()
        };
        assert!(meets(&[at(Weeks::Odd)], &[at(Weeks::Even)]).is_empty());
        assert_eq!(meets(&[at(Weeks::Odd)], &[at(Weeks::Every)]), ["A"]);
    }
}
