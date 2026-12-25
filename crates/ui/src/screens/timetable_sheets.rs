//! What P7.09's buttons open: a session (293:40857, changing one 1054:144147), copying
//! another group's week (293:41432), a period of the year (293:42947, changing one
//! 1054:148496) and which weeks are odd (1054:148590); dialogs on PC, sheets on a phone
//! (1054:149742).

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::contacts::Reader;
use wameedh_supa::timetables::{
    Class, Group, GroupWeek, Kind, Period, PeriodKind, Timetables as Book, Weeks,
};

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, Checkbox, Select, SelectOption, Sheet, TextField};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::contact_form::Picker;
use crate::screens::contacts::{capital, day as said_day, whole};
use crate::screens::sessions::{DateTimeSheet, PickBox, clean_time, ends_after};
use crate::screens::timetable_groups::{EditorsForm, GroupsForm};
use crate::screens::timetable_table::{RowSent, TableState};
use crate::screens::timetables::{day_name, minutes, place, year_of};

/// What was deleted and can still be undone.
#[derive(Debug, Clone, PartialEq)]
pub enum Gone {
    Class(Class, Group),
    Period(Period),
    /// All of a group's sessions.
    Week(Group),
}

/// How a dialog's saving goes.
#[derive(Clone, Copy)]
pub struct Saving {
    pub open: RwSignal<bool>,
    pub going: RwSignal<bool>,
    pub failed: RwSignal<Option<String>>,
}

impl Saving {
    pub fn new() -> Self {
        Self {
            open: RwSignal::new(false),
            going: RwSignal::new(false),
            failed: RwSignal::new(None),
        }
    }
    pub fn show(&self) {
        self.failed.set(None);
        self.open.set(true);
    }
    /// It went, or it didn't and says why.
    pub fn done(&self, failed: Option<String>) {
        self.going.set(false);
        if failed.is_none() {
            self.open.set(false);
        }
        self.failed.set(failed);
    }
}

/// The id of a session still being written.
pub const DRAFT: &str = "draft";

#[derive(Clone, Copy)]
pub struct ClassForm {
    pub saving: Saving,
    pub of: RwSignal<Group>,
    /// The session as it is saved; none for a new one.
    base: RwSignal<Option<Class>>,
    subject: RwSignal<String>,
    day: RwSignal<String>,
    from: RwSignal<String>,
    to: RwSignal<String>,
    kind: RwSignal<Option<Kind>>,
    room: RwSignal<String>,
    weeks: RwSignal<Weeks>,
    tried: RwSignal<bool>,
}

impl ClassForm {
    /// The new session as it would stand in the week, while its dialog is open.
    pub fn draft(&self, lang: Lang) -> Option<Class> {
        if !self.saving.open.get() || self.base.with(Option::is_some) {
            return None;
        }
        Some(Class {
            id: DRAFT.into(),
            day: self.day.get().parse().ok()?,
            from: self.from.get(),
            to: self.to.get(),
            subject: t(lang, "tt-new", None),
            ..Class::default()
        })
    }

    fn new() -> Self {
        Self {
            saving: Saving::new(),
            of: RwSignal::new(Group::default()),
            base: RwSignal::new(None),
            subject: RwSignal::new(String::new()),
            day: RwSignal::new(String::new()),
            from: RwSignal::new(String::new()),
            to: RwSignal::new(String::new()),
            kind: RwSignal::new(None),
            room: RwSignal::new(String::new()),
            weeks: RwSignal::new(Weeks::Every),
            tried: RwSignal::new(false),
        }
    }
    fn fill(&self, of: &Group, c: &Class) {
        self.of.set(of.clone());
        self.base.set((!c.id.is_empty()).then(|| c.clone()));
        self.subject.set(c.subject.clone());
        self.day.set(c.day.to_string());
        self.from.set(c.from.clone());
        self.to.set(c.to.clone());
        self.kind.set(c.kind);
        self.room.set(c.room.clone().unwrap_or_default());
        self.weeks.set(c.weeks);
        self.tried.set(false);
        self.saving.show();
    }
    /// A new one, on this day or the last with something, right after what is there.
    pub fn add(&self, g: &GroupWeek, day: Option<u8>) {
        let last = g.sessions.last().map(|c| c.day);
        let day = day.or(last).filter(|d| *d < 6).unwrap_or(0);
        let ends = g.sessions.iter().filter(|c| c.day == day);
        let start = ends
            .map(|c| minutes(&c.to) + 10)
            .max()
            .filter(|m| *m <= 16 * 60)
            .unwrap_or(8 * 60);
        let said = |m: i32| format!("{:02}:{:02}", m / 60, m % 60);
        let new = Class {
            day,
            from: said(start),
            to: said(start + 90),
            ..Class::default()
        };
        self.fill(&g.of, &new);
    }
    pub fn edit(&self, of: &Group, c: &Class) {
        self.fill(of, c);
    }
    pub fn written(&self) -> Class {
        let some = |s: String| Some(s.trim().to_string()).filter(|s| !s.is_empty());
        untrack(|| Class {
            id: self
                .base
                .with(|b| b.as_ref().map(|b| b.id.clone()))
                .unwrap_or_default(),
            day: self.day.get().parse().unwrap_or_default(),
            from: self.from.get(),
            to: self.to.get(),
            subject: self.subject.get().trim().to_string(),
            kind: self.kind.get(),
            room: some(self.room.get()),
            weeks: self.weeks.get(),
        })
    }
}

#[derive(Clone, Copy)]
pub struct PeriodForm {
    pub saving: Saving,
    base: RwSignal<Option<Period>>,
    name: RwSignal<String>,
    from: RwSignal<String>,
    to: RwSignal<String>,
    about: RwSignal<bool>,
    kind: RwSignal<PeriodKind>,
    /// "" is everyone; "L3" a level; "L3\u{1f}2" a group of it.
    who: RwSignal<String>,
    tried: RwSignal<bool>,
}

/// Between a level and its group in a choice's value.
const PART: char = '\u{1f}';
/// Everyone, in the list of who a period is for.
const EVERYONE: &str = "everyone";

fn who_value(g: &Group) -> String {
    match &g.group {
        Some(n) => format!("{}{PART}{n}", g.level),
        None => g.level.clone(),
    }
}

impl PeriodForm {
    fn new() -> Self {
        Self {
            saving: Saving::new(),
            base: RwSignal::new(None),
            name: RwSignal::new(String::new()),
            from: RwSignal::new(String::new()),
            to: RwSignal::new(String::new()),
            about: RwSignal::new(false),
            kind: RwSignal::new(PeriodKind::None),
            who: RwSignal::new(EVERYONE.into()),
            tried: RwSignal::new(false),
        }
    }
    fn fill(&self, p: &Period) {
        self.base.set((!p.id.is_empty()).then(|| p.clone()));
        self.name.set(p.name.clone());
        self.from.set(p.from.clone());
        self.to.set(p.to.clone());
        self.about.set(p.about);
        self.kind.set(p.kind);
        self.who.set(p.level.as_ref().map_or(EVERYONE.into(), |l| {
            who_value(&Group {
                level: l.clone(),
                group: p.group.clone(),
            })
        }));
        self.tried.set(false);
        self.saving.show();
    }
    /// A new one, today or on the first day of another year.
    pub fn add(&self, today: Day, year: &str) {
        let day = match year.parse::<i32>() {
            Ok(y) if y != year_of(today) => Day {
                year: y,
                month: 9,
                day: 1,
            },
            _ => today,
        };
        self.fill(&Period {
            from: day.iso(),
            to: day.iso(),
            kind: PeriodKind::None,
            ..Period::default()
        });
    }
    pub fn edit(&self, p: &Period) {
        self.fill(p);
    }
    pub fn written(&self) -> Period {
        untrack(|| {
            let who = self.who.get();
            let (level, group) = match who.split_once(PART) {
                _ if who == EVERYONE => (None, None),
                Some((l, g)) => (Some(l.to_string()), Some(g.to_string())),
                None => (Some(who), None),
            };
            Period {
                id: self
                    .base
                    .with(|b| b.as_ref().map(|b| b.id.clone()))
                    .unwrap_or_default(),
                name: self.name.get().trim().to_string(),
                from: self.from.get(),
                to: self.to.get(),
                kind: self.kind.get(),
                about: self.about.get(),
                level,
                group,
            }
        })
    }
}

#[derive(Clone, Copy)]
pub struct Doing {
    pub class: ClassForm,
    pub period: PeriodForm,
    pub table: TableState,
    pub copy: Saving,
    pub copy_to: RwSignal<Group>,
    copy_from: RwSignal<String>,
    pub count: Saving,
    pub odd: RwSignal<bool>,
    pub groups: GroupsForm,
    pub editors: EditorsForm,
    pub gone: RwSignal<Vec<Gone>>,
    pub delete_failed: RwSignal<Option<String>>,
    /// Who may change one didn't load.
    pub who_failed: RwSignal<Option<String>>,
}

impl Doing {
    pub fn new() -> Self {
        Self {
            class: ClassForm::new(),
            period: PeriodForm::new(),
            table: TableState::new(),
            copy: Saving::new(),
            copy_to: RwSignal::new(Group::default()),
            copy_from: RwSignal::new(String::new()),
            count: Saving::new(),
            odd: RwSignal::new(true),
            groups: GroupsForm::new(),
            editors: EditorsForm::new(),
            gone: RwSignal::new(Vec::new()),
            delete_failed: RwSignal::new(None),
            who_failed: RwSignal::new(None),
        }
    }
    /// Another account signed in: nothing of the last one stays.
    pub fn clear(&self) {
        let Picker { open, .. } = self.editors.picker;
        open.set(false);
        for s in [
            self.class.saving,
            self.period.saving,
            self.copy,
            self.count,
            self.groups.saving,
        ] {
            s.done(None);
        }
        self.table.clear();
        self.gone.set(Vec::new());
        self.delete_failed.set(None);
        self.who_failed.set(None);
    }
    pub fn copy_into(&self, of: &Group) {
        self.copy_to.set(of.clone());
        self.copy_from.set(String::new());
        self.copy.show();
    }
    pub fn count_weeks(&self, odd: bool) {
        self.odd.set(odd);
        self.count.show();
    }
    pub fn undo(&self, what: &Gone) {
        self.gone.update(|g| g.retain(|x| x != what));
    }
}

/// What the section does when it is asked.
#[derive(Clone, Copy)]
pub struct Acts {
    /// The session's dialog, as written.
    pub on_class: Callback<()>,
    pub on_period: Callback<()>,
    /// The first group's week becomes the second's.
    pub on_copy: Callback<(Group, Group)>,
    /// This week is odd, or even.
    pub on_count: Callback<bool>,
    /// Deletes it, once the time to undo is over.
    pub on_gone: Callback<Gone>,
    /// The groups' window, as written.
    pub on_groups: Callback<()>,
    /// Asks who may change it, and opens the window.
    pub on_who: Callback<Group>,
    /// Those picked, and nobody else, may change it.
    pub on_editors: Callback<Vec<Reader>>,
    /// A row of the sheet, as typed.
    pub on_row: Callback<RowSent>,
}

pub fn failure(lang: Lang, code: Option<String>) -> Option<impl IntoView> {
    let mut a = FluentArgs::new();
    a.set("code", whole(&code?));
    Some(view! {
        <p class="form-message form-message-error t-label-regular" role="alert">
            <IconView icon=Icon::Alert size=18 />
            <span>{t(lang, "tt-not-saved", Some(&a))}</span>
        </p>
    })
}

pub fn end_before(lang: Lang, start: String) -> impl IntoView {
    let mut a = FluentArgs::new();
    a.set("start", start);
    view! {
        <p class="form-message form-message-error t-label-regular" role="alert">
            <IconView icon=Icon::Alert size=18 />
            <span>{t(lang, "ws-end-before", Some(&a))}</span>
        </p>
    }
}

/// Boxes to choose one from; pressing the chosen one takes it off when none is possible.
#[component]
pub fn Choose<T: Copy + PartialEq + Send + Sync + 'static>(
    #[prop(into)] label: Signal<String>,
    value: RwSignal<T>,
    options: Vec<(T, &'static str)>,
    #[prop(optional)] none: Option<T>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let role = if none.is_some() {
        "group"
    } else {
        "radiogroup"
    };
    let one = options
        .into_iter()
        .map(|(v, key)| {
            let on = move || value.get() == v;
            let said = move || on().to_string();
            view! {
                <button type="button" class="choice-option t-label" class:choice-chosen=on
                    role=none.is_none().then_some("radio")
                    aria-checked=move || none.is_none().then(said)
                    aria-pressed=move || none.is_some().then(said)
                    on:click=move |_| value.set(match none {
                        Some(n) if value.get_untracked() == v => n,
                        _ => v,
                    })>{move || t(ui.lang.get(), key, None)}</button>
            }
        })
        .collect_view();
    view! { <div class="choice ct-kinds tt-choice" role=role aria-label=label>{one}</div> }
}

#[component]
pub fn TimetableSheets(
    doing: Doing,
    acts: Acts,
    #[prop(into)] book: Signal<Option<Book>>,
    phone: bool,
    #[prop(into)] offline: Signal<bool>,
    today: Day,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |id: &'static str| Signal::derive(move || t(ui.lang.get(), id, None));
    // Cancel and the action, Delete at the other end; on a phone one under the other.
    let ends = move |s: Saving,
                     label: Signal<String>,
                     go: Callback<()>,
                     delete: Option<(Signal<bool>, Callback<()>)>| {
        let delete = move || {
            delete.map(|(there, run)| {
                view! {
                    <Show when=move || there.get()>
                        <span class="ct-delete">
                            <Button label=tr("pq-delete") kind=ButtonKind::Quiet disabled=s.going on_click=run />
                        </span>
                    </Show>
                }
            })
        };
        let act = move || {
            view! { <Button label=label busy=s.going disabled=offline on_click=go /> }
        };
        if phone {
            view! {
                <span class="ct-wide-action tt-ends">{act()} {delete()}</span>
            }
            .into_any()
        } else {
            view! {
                {delete()}
                <Button label=tr("profile-cancel") kind=ButtonKind::Quiet disabled=s.going
                    on_click=Callback::new(move |_| s.open.set(false)) />
                {act()}
            }
            .into_any()
        }
    };
    let titled = move |new: &'static str, old: &'static str, is_new: Signal<bool>| {
        Signal::derive(move || t(ui.lang.get(), if is_new.get() { new } else { old }, None))
    };

    let form = doing.class;
    let class_new = Signal::derive(move || form.base.with(Option::is_none));
    let clock_open = RwSignal::new(false);
    let clock_on = RwSignal::new("start");
    let no_day = RwSignal::new(String::new());
    let times_wrong =
        move || !ends_after(&form.from.get(), &form.to.get()) || form.from.get() == form.to.get();
    let class_go = Callback::new(move |_: ()| {
        form.tried.set(true);
        let c = form.written();
        if c.subject.is_empty() || clean_time(&c.from).is_none() || c.from >= c.to {
            return;
        }
        if form.base.with_untracked(|b| b.as_ref() == Some(&c)) {
            form.saving.open.set(false);
            return;
        }
        acts.on_class.run(());
    });
    let no_subject = Signal::derive(move || {
        (form.tried.get() && form.subject.with(|s| s.trim().is_empty()))
            .then(|| t(ui.lang.get(), "tt-no-subject", None))
    });
    let days = Signal::derive(move || {
        let lang = ui.lang.get();
        let friday = form.base.with(|b| b.as_ref().is_some_and(|b| b.day == 6));
        (0..=6)
            .filter(|d| *d < 6 || friday)
            .map(|d| SelectOption {
                value: d.to_string(),
                label: day_name(lang, d),
            })
            .collect::<Vec<_>>()
    });
    let pick_time = move |on: &'static str| {
        Callback::new(move |_| {
            clock_on.set(on);
            clock_open.set(true);
        })
    };
    let class_delete = Callback::new(move |_: ()| {
        if let Some(b) = form.base.get_untracked() {
            form.saving.open.set(false);
            acts.on_gone.run(Gone::Class(b, form.of.get_untracked()));
        }
    });

    let per = doing.period;
    let period_new = Signal::derive(move || per.base.with(Option::is_none));
    let from_open = RwSignal::new(false);
    let to_open = RwSignal::new(false);
    let unused = (
        RwSignal::new(String::new()),
        RwSignal::new(String::new()),
        RwSignal::new("date"),
        RwSignal::new("date"),
    );
    // The end goes along when the start is put after it.
    Effect::new(move |was: Option<String>| {
        let from = per.from.get();
        if was.is_some_and(|w| w != from) && per.to.with_untracked(|t| *t < from) {
            per.to.set(from.clone());
        }
        from
    });
    let shown = move |v: RwSignal<String>| {
        Signal::derive(move || {
            let lang = ui.lang.get();
            // This school year goes without saying.
            let known = |d: Day| {
                if year_of(d) == year_of(today) {
                    d.year
                } else {
                    today.year
                }
            };
            Day::parse(&v.get())
                .map(|d| capital(&said_day(lang, &d.iso(), known(d))))
                .unwrap_or_default()
        })
    };
    let period_go = Callback::new(move |_: ()| {
        per.tried.set(true);
        let p = per.written();
        if p.name.is_empty() || p.from > p.to {
            return;
        }
        if per.base.with_untracked(|b| b.as_ref() == Some(&p)) {
            per.saving.open.set(false);
            return;
        }
        acts.on_period.run(());
    });
    let no_name = Signal::derive(move || {
        (per.tried.get() && per.name.with(|s| s.trim().is_empty()))
            .then(|| t(ui.lang.get(), "tt-no-name", None))
    });
    let period_delete = Callback::new(move |_: ()| {
        if let Some(b) = per.base.get_untracked() {
            per.saving.open.set(false);
            acts.on_gone.run(Gone::Period(b));
        }
    });
    let whos = Signal::derive(move || {
        let lang = ui.lang.get();
        let mut all = vec![SelectOption {
            value: EVERYONE.into(),
            label: t(lang, "tt-everyone", None),
        }];
        let mut add = |g: Group| {
            let value = who_value(&g);
            if !all.iter().any(|o| o.value == value) {
                all.push(SelectOption {
                    value,
                    label: place(lang, &g),
                });
            }
        };
        book.with(|b| {
            for w in b.iter().flat_map(|b| &b.groups) {
                add(Group {
                    level: w.of.level.clone(),
                    group: None,
                });
                add(w.of.clone());
            }
        });
        // One it is for already, taken out since.
        per.base.with(|b| {
            if let Some(level) = b.as_ref().and_then(|b| b.level.clone()) {
                add(Group {
                    level,
                    group: b.as_ref().and_then(|b| b.group.clone()),
                });
            }
        });
        all
    });

    let sources = Memo::new(move |_| {
        let to = doing.copy_to.get();
        book.with(|b| {
            let all = b.iter().flat_map(|b| &b.groups);
            all.filter(|g| g.of != to && !g.sessions.is_empty())
                .map(|g| g.of.clone())
                .collect::<Vec<_>>()
        })
    });
    // The same level's first, if it has one.
    Effect::new(move |_| {
        if doing.copy.open.get() && doing.copy_from.with(String::is_empty) {
            let level = doing.copy_to.with(|t| t.level.clone());
            let from = sources.with(|s| s.iter().find(|g| g.level == level).or(s.first()).cloned());
            if let Some(g) = from {
                doing.copy_from.set(who_value(&g));
            }
        }
    });
    let source_options = Signal::derive(move || {
        let lang = ui.lang.get();
        sources.with(|s| {
            let all = s.iter().map(|g| SelectOption {
                value: who_value(g),
                label: place(lang, g),
            });
            all.collect::<Vec<_>>()
        })
    });
    let copy_go = Callback::new(move |_: ()| {
        let from = doing.copy_from.get_untracked();
        let from = sources.with_untracked(|s| s.iter().find(|g| who_value(g) == from).cloned());
        if let Some(from) = from {
            acts.on_copy.run((from, doing.copy_to.get_untracked()));
        }
    });
    let to_named = move |key: &'static str| {
        let mut a = FluentArgs::new();
        a.set("name", doing.copy_to.with(|g| place(ui.lang.get(), g)));
        t(ui.lang.get(), key, Some(&a))
    };
    // Only when there is something it replaces.
    let replaces = move || {
        let full = book.with(|b| {
            let mut all = b.iter().flat_map(|b| &b.groups);
            doing
                .copy_to
                .with(|t| all.any(|g| g.of == *t && !g.sessions.is_empty()))
        });
        full.then(|| view! { <p class="tt-says t-body">{to_named("tt-copy-body")}</p> })
    };

    let no_kind: Option<Kind> = None;
    let kinds = vec![
        (Some(Kind::Lecture), "tt-lecture"),
        (Some(Kind::Tutorial), "tt-tutorial"),
        (Some(Kind::Lab), "tt-lab"),
    ];
    let weeks = vec![
        (Weeks::Every, "tt-every-week"),
        (Weeks::Odd, "tt-odd-weeks"),
        (Weeks::Even, "tt-even-weeks"),
    ];
    let effects = vec![
        (PeriodKind::None, "tt-no-classes"),
        (PeriodKind::Exams, "tt-exams"),
        (PeriodKind::Mark, "tt-mark"),
    ];
    let odd_or_even = vec![(true, "tt-odd"), (false, "tt-even")];
    view! {
        <Sheet open=form.saving.open title=titled("tt-add", "tt-change", class_new) form=true wide=true
            actions=Box::new(move || ends(form.saving,
                titled("ct-add", "profile-save", class_new), class_go,
                Some((Signal::derive(move || !class_new.get()), class_delete))))>
            <div class="ct-sheet tt-form">
                {move || failure(ui.lang.get(), form.saving.failed.get())}
                <TextField label=tr("tt-subject-must") value=form.subject error=no_subject
                    autocomplete="off" />
                <Select label=tr("tt-day") options=days value=form.day />
                <div class="tt-two">
                    <PickBox label=tr("tt-from") shown=form.from on_click=pick_time("start") />
                    <PickBox label=tr("tt-to") shown=form.to on_click=pick_time("end") />
                </div>
                {move || times_wrong().then(|| end_before(ui.lang.get(), form.from.get()))}
                <Choose label=tr("tt-kind") value=form.kind none=no_kind options=kinds />
                <TextField label=tr("tt-room") value=form.room autocomplete="off" />
                <Choose label=tr("tt-weeks") value=form.weeks options=weeks />
            </div>
        </Sheet>
        <DateTimeSheet open=clock_open day=no_day starts=form.from ends=form.to
            marked=Signal::stored(Vec::new()) focus=clock_on times_only=true />

        <Sheet open=doing.copy.open title=Signal::derive(move || to_named("tt-copy-into")) form=true wide=true
            actions=Box::new(move || ends(doing.copy, tr("tt-copy-go"), copy_go, None))>
            <div class="ct-sheet tt-form">
                {move || failure(ui.lang.get(), doing.copy.failed.get())}
                <Select label=tr("tt-from") options=source_options value=doing.copy_from />
                {replaces}
            </div>
        </Sheet>

        <Sheet open=per.saving.open title=titled("tt-add-period", "tt-change-period", period_new) form=true wide=true
            actions=Box::new(move || ends(per.saving,
                titled("ct-add", "profile-save", period_new), period_go,
                Some((Signal::derive(move || !period_new.get()), period_delete))))>
            <div class="ct-sheet tt-form">
                {move || failure(ui.lang.get(), per.saving.failed.get())}
                <TextField label=tr("tt-name-must") value=per.name error=no_name autocomplete="off" />
                <div class="tt-two">
                    <PickBox label=tr("tt-from") shown=shown(per.from) on_click=Callback::new(move |_| from_open.set(true)) />
                    <PickBox label=tr("tt-to") shown=shown(per.to) on_click=Callback::new(move |_| to_open.set(true)) />
                </div>
                {move || (per.from.get() > per.to.get()).then(|| end_before(ui.lang.get(), shown(per.from).get()))}
                <div class="tt-moves t-body">
                    <Checkbox checked=per.about label=tr("tt-may-move") />
                    <span aria-hidden="true" on:click=move |_| per.about.update(|a| *a = !*a)>{tr("tt-may-move")}</span>
                </div>
                <Choose label=tr("tt-what") value=per.kind options=effects />
                <Select label=tr("tt-who") options=whos value=per.who />
            </div>
        </Sheet>
        <DateTimeSheet open=from_open day=per.from starts=unused.0 ends=unused.1
            marked=Signal::stored(Vec::new()) focus=unused.2 day_only=true />
        <DateTimeSheet open=to_open day=per.to starts=unused.0 ends=unused.1
            marked=Signal::stored(Vec::new()) focus=unused.3 day_only=true />

        <Sheet open=doing.count.open title=tr("tt-this-week") form=true wide=true
            actions=Box::new(move || ends(doing.count, tr("profile-save"),
                Callback::new(move |_| acts.on_count.run(doing.odd.get_untracked())), None))>
            <div class="ct-sheet tt-form">
                {move || failure(ui.lang.get(), doing.count.failed.get())}
                <Choose label=tr("tt-this-week") value=doing.odd options=odd_or_even />
                <p class="tt-says t-body">{tr("tt-counted")}</p>
            </div>
        </Sheet>
    }
}

/// The sample dialogs of the debug page.
pub fn show_sample(lang: Lang, doing: Doing, book: &Book, state: &str) {
    let Some(g) = book
        .groups
        .iter()
        .find(|g| g.of.level == "L3" && g.of.group.as_deref() == Some("2"))
    else {
        return;
    };
    let say = |en: &str, fr: &str, ar: &str| {
        match lang {
            Lang::En => en,
            Lang::Fr => fr,
            Lang::Ar => ar,
        }
        .to_string()
    };
    let not_saved = |s: Saving| s.failed.set(Some("D-500".into()));
    match state {
        "session" | "nosubject" | "sessionnotsaved" | "sessionend" => {
            doing.class.add(g, Some(2));
            doing.class.from.set("13:00".into());
            doing.class.to.set("14:30".into());
            if state == "nosubject" {
                doing.class.tried.set(true);
                return;
            }
            let subject = say("Electromagnetism", "Électromagnétisme", "الكهرومغناطيسية");
            doing.class.subject.set(subject);
            doing.class.kind.set(Some(Kind::Tutorial));
            doing.class.room.set("A12".into());
            if state == "sessionnotsaved" {
                not_saved(doing.class.saving);
            }
            if state == "sessionend" {
                doing.class.to.set("12:00".into());
            }
        }
        "change" => {
            if let Some(c) = g.sessions.iter().find(|c| c.id == "signals") {
                doing.class.edit(&g.of, c);
            }
        }
        "copy" => {
            doing.copy_into(&g.of);
            doing.copy_from.set(format!("L2{PART}2"));
        }
        "period" | "noname" => {
            doing.period.fill(&Period {
                name: if state == "noname" {
                    String::new()
                } else {
                    say("Open days", "Portes ouvertes", "الأبواب المفتوحة")
                },
                from: "2027-02-07".into(),
                to: "2027-02-08".into(),
                kind: PeriodKind::Mark,
                ..Period::default()
            });
            doing.period.tried.set(state == "noname");
        }
        "changeperiod" => {
            if let Some(p) = book.periods.iter().find(|p| p.id == "ramadan") {
                doing.period.edit(p);
            }
        }
        "oddeven" => doing.count_weeks(false),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_session_comes_after_the_day_s_last() {
        Owner::new().set();
        let class = |day, from: &str, to: &str| Class {
            id: "a".into(),
            day,
            from: from.into(),
            to: to.into(),
            subject: "Maths".into(),
            ..Class::default()
        };
        let g = GroupWeek {
            sessions: vec![class(1, "08:00", "09:30"), class(3, "15:00", "17:00")],
            ..GroupWeek::default()
        };
        let form = ClassForm::new();
        let at = |day| {
            form.add(&g, day);
            let c = form.written();
            assert!(c.id.is_empty() && c.kind.is_none() && c.room.is_none());
            (c.day, c.from, c.to)
        };
        assert_eq!(at(Some(1)), (1, "09:40".into(), "11:10".into()));
        assert_eq!(at(Some(2)), (2, "08:00".into(), "09:30".into()));
        // After 16:00 it starts the day again: they change it.
        assert_eq!(at(None), (3, "08:00".into(), "09:30".into()));
    }

    #[test]
    fn who_a_period_is_for_comes_back_the_same() {
        Owner::new().set();
        let form = PeriodForm::new();
        for (level, group) in [(None, None), (Some("L3"), None), (Some("L3"), Some("2"))] {
            let p = Period {
                id: "p".into(),
                name: "Tests".into(),
                from: "2027-01-03".into(),
                to: "2027-01-07".into(),
                level: level.map(String::from),
                group: group.map(String::from),
                ..Period::default()
            };
            form.edit(&p);
            assert_eq!(form.written(), p);
        }
    }
}
