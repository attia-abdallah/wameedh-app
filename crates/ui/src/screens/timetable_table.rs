//! P7.09's week as a sheet (329:80462, typing 329:80809): a row a session, typed like a
//! spreadsheet. "su", "930" and "td" are understood; a row is saved when it is left or with
//! Enter, and one that wasn't stays as typed until it is.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::timetables::{Class, Group, GroupWeek, Kind, Weeks};

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, IconButton};
use crate::i18n::t;
use crate::icons::Icon;
use crate::screens::sessions::{clean_time, ends_after};
use crate::screens::timetable_sheets::{Acts, Gone};
use crate::screens::timetables::{day_name, kind_word, weeks_word};

const DAY: usize = 0;
const FROM: usize = 1;
const TO: usize = 2;
const SUBJECT: usize = 3;
const KIND: usize = 4;
const ROOM: usize = 5;
const WEEKS: usize = 6;
const HEADS: [&str; 7] = [
    "tt-day",
    "tt-from",
    "tt-to",
    "tt-subject",
    "tt-kind",
    "tt-room",
    "tt-weeks",
];

type Cells = [String; 7];

#[derive(Debug, Clone, PartialEq)]
struct Row {
    key: u32,
    of: Group,
    /// As it is saved; none for a new one.
    base: Option<Class>,
    cells: Cells,
    /// On its way.
    going: bool,
    /// Left again while it was: it goes once more.
    waits: bool,
    /// Left with something missing or not understood.
    tried: bool,
    failed: Option<String>,
}

impl Row {
    /// The session as it was before, or an empty one.
    fn was(&self) -> Class {
        self.base.clone().unwrap_or_default()
    }
    fn changed(&self, lang: Lang) -> bool {
        match (&self.base, read(&self.cells, &self.was())) {
            (Some(b), Ok(now)) => *b != now,
            (Some(b), Err(_)) => self.cells != said(lang, b),
            // A new row's day comes from the row before it.
            (None, _) => self.cells[FROM..].iter().any(|c| !c.trim().is_empty()),
        }
    }
}

#[derive(Clone, Copy)]
pub struct TableState {
    rows: RwSignal<Vec<Row>>,
    next: StoredValue<u32>,
}

/// A row on its way to the server: its group, its key here and what it says.
pub type RowSent = (Group, u32, Class);

fn said(lang: Lang, c: &Class) -> Cells {
    [
        day_name(lang, c.day),
        c.from.clone(),
        c.to.clone(),
        c.subject.clone(),
        c.kind.map(|k| kind_word(lang, k)).unwrap_or_default(),
        c.room.clone().unwrap_or_default(),
        weeks_word(lang, c.weeks),
    ]
}

const LANGS: [Lang; 3] = [Lang::En, Lang::Fr, Lang::Ar];

/// Letters only, without capitals or accents: "Mér." and "mer" are the same.
fn plain(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .filter(|c| c.is_alphabetic())
        .map(|c| match c {
            'é' | 'è' | 'ê' => 'e',
            'à' | 'â' => 'a',
            'أ' | 'إ' | 'آ' => 'ا',
            c => c,
        })
        .collect()
}

/// The one these letters start; none when they start two.
fn starts<T: Copy + PartialEq>(typed: &str, all: impl Iterator<Item = (String, T)>) -> Option<T> {
    let typed = plain(typed);
    if typed.is_empty() {
        return None;
    }
    let mut found = None;
    for (name, v) in all {
        let name = plain(&name);
        if name == typed {
            return Some(v);
        }
        if name.starts_with(&typed) {
            if found.is_some_and(|f| f != v) {
                return None;
            }
            found = Some(v);
        }
    }
    found
}

/// The days' whole names: what is typed may be longer than "Sun".
const DAYS: [[&str; 3]; 7] = [
    ["Saturday", "samedi", "السبت"],
    ["Sunday", "dimanche", "الأحد"],
    ["Monday", "lundi", "الإثنين"],
    ["Tuesday", "mardi", "الثلاثاء"],
    ["Wednesday", "mercredi", "الأربعاء"],
    ["Thursday", "jeudi", "الخميس"],
    ["Friday", "vendredi", "الجمعة"],
];

fn day_typed(s: &str) -> Option<u8> {
    let all = (0..7_u8).flat_map(|d| DAYS[usize::from(d)].map(|n| (n.to_string(), d)));
    // Arabic days are often written without their article.
    let bare = (0..7_u8).map(|d| (DAYS[usize::from(d)][2].replacen("ال", "", 1), d));
    starts(s, all.chain(bare))
}

fn kind_typed(s: &str) -> Option<Kind> {
    let own = [
        ("cours", Kind::Lecture),
        ("td", Kind::Tutorial),
        ("tutorat", Kind::Tutorial),
        ("tp", Kind::Lab),
        ("laboratoire", Kind::Lab),
        ("laboratory", Kind::Lab),
    ];
    let words = [Kind::Lecture, Kind::Tutorial, Kind::Lab]
        .into_iter()
        .flat_map(|k| LANGS.map(|l| (kind_word(l, k), k)));
    starts(
        s,
        own.into_iter()
            .map(|(w, k)| (w.to_string(), k))
            .chain(words),
    )
}

fn weeks_typed(s: &str) -> Option<Weeks> {
    let words = [Weeks::Odd, Weeks::Even]
        .into_iter()
        .flat_map(|w| LANGS.map(|l| (weeks_word(l, w), w)));
    let every = LANGS.map(|l| (t(l, "tt-every-week", None), Weeks::Every));
    starts(s, words.chain(every))
}

/// The row as a session, or its first cell that can't be read.
fn read(cells: &Cells, was: &Class) -> Result<Class, usize> {
    let cell = |i: usize| cells[i].trim().to_string();
    let some = |i: usize| (!cell(i).is_empty()).then(|| cell(i));
    let day = day_typed(&cell(DAY)).ok_or(DAY)?;
    let from = clean_time(&cell(FROM)).ok_or(FROM)?;
    let to = clean_time(&cell(TO)).ok_or(TO)?;
    if from >= to || !ends_after(&from, &to) {
        return Err(TO);
    }
    let subject = some(SUBJECT).ok_or(SUBJECT)?;
    let kind = match some(KIND) {
        Some(k) => Some(kind_typed(&k).ok_or(KIND)?),
        None => None,
    };
    let weeks = match some(WEEKS) {
        Some(w) => weeks_typed(&w).ok_or(WEEKS)?,
        None => Weeks::Every,
    };
    Ok(Class {
        id: was.id.clone(),
        day,
        from,
        to,
        subject,
        kind,
        room: some(ROOM),
        weeks,
    })
}

/// What is wrong with a row, for the line under the sheet.
fn wrong(lang: Lang, row: &Row, cell: usize) -> String {
    let start = clean_time(&row.cells[FROM]);
    let end = clean_time(&row.cells[TO]);
    let mut a = FluentArgs::new();
    a.set("start", start.clone().unwrap_or_default());
    let key = match cell {
        DAY => "tt-row-day",
        TO if start.is_some() && end.is_some() => "ws-end-before",
        FROM | TO => "tt-row-time",
        SUBJECT => "tt-no-subject",
        KIND => "tt-row-kind",
        _ => "tt-row-weeks",
    };
    t(lang, key, Some(&a))
}

impl TableState {
    pub fn new() -> Self {
        Self {
            rows: RwSignal::new(Vec::new()),
            next: StoredValue::new(0),
        }
    }
    pub fn clear(&self) {
        self.rows.set(Vec::new());
    }
    fn key(&self) -> u32 {
        self.next
            .try_update_value(|n| {
                *n += 1;
                *n
            })
            .unwrap_or_default()
    }
    fn change(&self, key: u32, f: impl FnOnce(&mut Row)) {
        self.rows.update(|all| {
            if let Some(r) = all.iter_mut().find(|r| r.key == key) {
                f(r);
            }
        });
    }
    /// The code of a row that wasn't saved.
    pub fn failed(&self) -> Option<String> {
        self.rows
            .with(|all| all.iter().find_map(|r| r.failed.clone()))
    }
    /// The rows that weren't saved go again.
    pub fn again(&self, lang: Lang, on_row: Callback<RowSent>) {
        let all: Vec<_> = self.rows.with_untracked(|all| {
            let failed = all.iter().filter(|r| r.failed.is_some());
            failed.map(|r| r.key).collect()
        });
        for key in all {
            self.leave(lang, key, on_row);
        }
    }
    /// A row was saved, as this.
    pub fn saved(&self, key: u32, c: &Class) {
        self.change(key, |r| {
            r.going = false;
            r.failed = None;
            r.base = Some(c.clone());
        });
    }
    pub fn not_saved(&self, key: u32, code: String) {
        self.change(key, |r| {
            r.going = false;
            r.failed = Some(code);
        });
    }
    /// What the week looks like with the rows that aren't saved yet.
    pub fn over(&self, of: &Group, sessions: &mut Vec<Class>) {
        self.rows.with(|all| {
            for r in all.iter().filter(|r| r.of == *of) {
                if r.failed.is_none() && !r.going {
                    continue;
                }
                if let Ok(now) = read(&r.cells, &r.was()) {
                    match sessions
                        .iter_mut()
                        .find(|s| !s.id.is_empty() && s.id == now.id)
                    {
                        Some(s) => *s = now,
                        None => sessions.push(now),
                    }
                }
            }
        });
        sessions.sort_by(|a, b| (a.day, &a.from).cmp(&(b.day, &b.from)));
    }

    /// The rows of this week as it is saved; what is being typed stays.
    fn follow(&self, lang: Lang, week: &GroupWeek) {
        let next = || self.key();
        self.rows.update(|all| {
            all.retain(|r| {
                let mine = r.of == week.of;
                let there = r
                    .base
                    .as_ref()
                    .is_none_or(|b| week.sessions.iter().any(|s| s.id == b.id));
                // Another group's rows stay only while something isn't saved.
                if mine {
                    there
                } else {
                    r.going || r.failed.is_some() || r.changed(lang)
                }
            });
            let mut at = 0;
            for s in &week.sessions {
                let here = all
                    .iter()
                    .position(|r| r.of == week.of && r.base.as_ref().is_some_and(|b| b.id == s.id));
                if let Some(i) = here {
                    let r = &mut all[i];
                    if !r.changed(lang) && !r.going {
                        r.cells = said(lang, s);
                        r.base = Some(s.clone());
                    }
                    at = i + 1;
                } else {
                    all.insert(
                        at,
                        Row {
                            key: next(),
                            of: week.of.clone(),
                            base: Some(s.clone()),
                            cells: said(lang, s),
                            going: false,
                            waits: false,
                            tried: false,
                            failed: None,
                        },
                    );
                    at += 1;
                }
            }
        });
    }

    /// An empty row at the end, on the day of the one before it.
    fn add(&self, lang: Lang, of: &Group) -> u32 {
        let key = self.key();
        self.rows.update(|all| {
            let day = all.iter().rfind(|r| r.of == *of);
            let day = day
                .and_then(|r| day_typed(&r.cells[DAY]))
                .unwrap_or_default();
            let mut cells = Cells::default();
            cells[DAY] = day_name(lang, day);
            all.push(Row {
                key,
                of: of.clone(),
                base: None,
                cells,
                going: false,
                waits: false,
                tried: false,
                failed: None,
            });
        });
        key
    }

    /// The row was left: saved when it changed and can be read.
    fn leave(&self, lang: Lang, key: u32, on_row: Callback<RowSent>) {
        let Some(row) = self
            .rows
            .with_untracked(|all| all.iter().find(|r| r.key == key).cloned())
        else {
            return;
        };
        if !row.changed(lang) {
            if row.base.is_none() {
                self.rows.update(|all| all.retain(|r| r.key != key));
            } else {
                self.change(key, |r| {
                    r.tried = false;
                    r.failed = None;
                    r.cells = said(lang, &r.was());
                });
            }
            return;
        }
        if row.going {
            self.change(key, |r| r.waits = true);
            return;
        }
        match read(&row.cells, &row.was()) {
            Ok(c) => {
                self.change(key, |r| {
                    r.cells = said(lang, &c);
                    r.going = true;
                    r.waits = false;
                    r.tried = false;
                    r.failed = None;
                });
                on_row.run((row.of, key, c));
            }
            Err(_) => self.change(key, |r| {
                r.tried = true;
                r.failed = None;
            }),
        }
    }

    /// A sample row left with something missing.
    pub fn sample_wrong(&self, lang: Lang, week: &GroupWeek) {
        self.sample(lang, week, None);
        self.rows.update(|all| {
            if let Some(r) = all.last_mut() {
                r.cells[FROM] = "10:00".into();
                r.tried = true;
            }
        });
    }

    /// A sample row for the debug page: typed so far, or not saved.
    pub fn sample(&self, lang: Lang, week: &GroupWeek, failed: Option<&str>) {
        self.follow(lang, week);
        match failed {
            Some(code) => {
                let key = self.rows.with_untracked(|all| all[1].key);
                self.not_saved(key, code.into());
            }
            None => {
                let key = self.add(lang, &week.of);
                self.change(key, |r| r.cells[FROM] = "10:".into());
            }
        }
    }
}

#[component]
pub fn Table(
    table: TableState,
    #[prop(into)] week: Signal<Option<GroupWeek>>,
    #[prop(into)] writes: Signal<bool>,
    acts: Acts,
    /// The last row's cell being typed in (debug page only).
    #[prop(optional)]
    typing: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |id: &'static str| Signal::derive(move || t(ui.lang.get(), id, None));
    let root = NodeRef::<leptos::html::Div>::new();
    let inside = RwSignal::new(false);
    Effect::new(move |_| {
        let lang = ui.lang.get();
        if let Some(w) = week.get() {
            untrack(|| table.follow(lang, &w));
        }
    });
    // Changed again while it was on its way.
    Effect::new(move |_| {
        let again: Vec<_> = table.rows.with(|all| {
            let ready = all.iter().filter(|r| r.waits && !r.going);
            ready.map(|r| r.key).collect()
        });
        for key in again {
            table.change(key, |r| r.waits = false);
            table.leave(ui.lang.get_untracked(), key, acts.on_row);
        }
    });
    let focus = move |key: u32, cell: usize| {
        set_timeout(
            move || {
                use wasm_bindgen::JsCast;
                if let Some(el) = root
                    .try_get_untracked()
                    .flatten()
                    .and_then(|r| {
                        r.query_selector(&format!("[data-row=\"{key}\"] [data-cell=\"{cell}\"]"))
                            .ok()
                            .flatten()
                    })
                    .and_then(|e| e.dyn_into::<web_sys::HtmlInputElement>().ok())
                {
                    let _ = el.focus();
                    el.select();
                }
            },
            std::time::Duration::from_millis(20),
        );
    };
    let of = move || week.with_untracked(|w| w.as_ref().map(|w| w.of.clone()));
    let add = move || {
        if let Some(of) = of() {
            let lang = ui.lang.get_untracked();
            focus(table.add(lang, &of), DAY);
        }
    };
    if typing {
        Effect::new(move |_| {
            if let Some(r) = table.rows.with_untracked(|all| all.last().map(|r| r.key)) {
                focus(r, FROM);
            }
        });
    }
    // Enter goes to the row under it, or starts one.
    let enter = move |key: u32| {
        let below = table.rows.with_untracked(|all| {
            let me = all.iter().find(|r| r.key == key)?;
            let mut mine = all.iter().filter(|r| r.of == me.of);
            mine.find(|r| r.key == key)?;
            mine.next().map(|r| r.key)
        });
        match below {
            Some(k) => focus(k, DAY),
            None => add(),
        }
    };
    let keys = move || {
        let of = week.with(|w| w.as_ref().map(|w| w.of.clone()));
        table.rows.with(|all| {
            let mine = all.iter().filter(|r| Some(&r.of) == of.as_ref());
            mine.map(|r| r.key).collect::<Vec<_>>()
        })
    };
    let one = move |key: u32| {
        let with = move |f: &dyn Fn(&Row) -> bool| {
            table
                .rows
                .with(|all| all.iter().find(|r| r.key == key).is_some_and(f))
        };
        let cells = (0..7_usize)
            .map(|i| {
                let value = move || {
                    table
                        .rows
                        .with(|all| all.iter().find(|r| r.key == key).map(|r| r.cells[i].clone()))
                        .unwrap_or_default()
                };
                let bad = move || with(&|r| r.tried && read(&r.cells, &r.was()).err() == Some(i));
                view! {
                    <td>
                        <input class="tt-cell" class:t-body=i != SUBJECT class:t-body-strong=i == SUBJECT
                            type="text" autocomplete="off" spellcheck="false" data-cell=i
                            inputmode=if i == FROM || i == TO { "numeric" } else { "text" }
                            maxlength=if i == SUBJECT { "120" } else { "60" }
                            dir=(i == SUBJECT || i == ROOM).then_some("auto")
                            aria-label=tr(HEADS[i])
                            aria-invalid=move || bad().then_some("true")
                            readonly=move || !writes.get()
                            prop:value=value
                            on:focus=move |ev| if writes.get_untracked() {
                                event_target::<web_sys::HtmlInputElement>(&ev).select();
                            }
                            on:input=move |ev| {
                                let v = event_target_value(&ev);
                                table.change(key, |r| r.cells[i] = v);
                            }
                            on:keydown=move |ev| if ev.key() == "Enter" && !ev.is_composing() {
                                ev.prevent_default();
                                if writes.get_untracked() { enter(key) }
                            } />
                    </td>
                }
            })
            .collect_view();
        let off = Callback::new(move |_: ()| {
            let row = table
                .rows
                .with_untracked(|all| all.iter().find(|r| r.key == key).cloned());
            let Some(row) = row else { return };
            table.rows.update(|all| all.retain(|r| r.key != key));
            if let Some(b) = row.base {
                acts.on_gone.run(Gone::Class(b, row.of));
            }
        });
        view! {
            <tr class="tt-row" data-row=key
                on:focusin=move |_| inside.set(true)
                on:focusout=move |ev| {
                    use wasm_bindgen::JsCast;
                    let next = ev.related_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok());
                    let at = |e: &web_sys::Element, s: &str| e.closest(s).ok().flatten();
                    inside.set(next.as_ref().is_some_and(|e| at(e, ".tt-row").is_some()));
                    let stays = next.is_some_and(|e| at(&e, &format!("[data-row=\"{key}\"]")).is_some());
                    if !stays && writes.get_untracked() {
                        // After what was pressed has been done: it may have taken the row off.
                        set_timeout(
                            move || table.leave(ui.lang.get_untracked(), key, acts.on_row),
                            std::time::Duration::ZERO,
                        );
                    }
                }>
                {cells}
                <td class="tt-off">
                    <Show when=move || writes.get()>
                        <IconButton icon=Icon::Close label=tr("tt-take-off") on_click=off />
                    </Show>
                </td>
            </tr>
        }
    };
    let foot = move || {
        let lang = ui.lang.get();
        let of = week.with(|w| w.as_ref().map(|w| w.of.clone()));
        let bad = table.rows.with(|all| {
            all.iter()
                .filter(|r| r.tried && Some(&r.of) == of.as_ref())
                .find_map(|r| Some(wrong(lang, r, read(&r.cells, &r.was()).err()?)))
        });
        if let Some(bad) = bad {
            return Some(
                view! { <p class="tt-foot tt-foot-bad t-label-regular" role="alert">{bad}</p> }
                    .into_any(),
            );
        }
        if !writes.get() {
            return None;
        }
        Some(if inside.get() {
            view! { <p class="tt-foot t-caption">{t(lang, "tt-typing", None)}</p> }.into_any()
        } else {
            view! {
                <div class="tt-add-row"><Button label=tr("tt-add-row") kind=ButtonKind::Secondary on_click=Callback::new(move |_| add()) /></div>
            }
            .into_any()
        })
    };
    view! {
        <div class="tt-sheet" node_ref=root>
            <table class="tt-table">
                <thead>
                    <tr>
                        {HEADS.map(|h| view! { <th scope="col" class="t-label">{tr(h)}</th> }).collect_view()}
                        <td></td>
                    </tr>
                </thead>
                <tbody>
                    <For each=keys key=|k| *k let:k>{one(k)}</For>
                </tbody>
            </table>
            {foot}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(c: [&str; 7]) -> Cells {
        c.map(String::from)
    }

    #[test]
    fn what_is_typed_in_any_language_is_understood() {
        for (typed, day) in [
            ("sa", 0),
            ("su", 1),
            ("Dim.", 1),
            ("lun", 2),
            ("mercredi", 4),
            ("th", 5),
            ("jeu", 5),
            ("الاثنين", 2),
            ("أحد", 1),
        ] {
            assert_eq!(day_typed(typed), Some(day), "{typed}");
        }
        // Tuesday or Thursday, samedi or Saturday (the same day), mardi or mercredi.
        assert_eq!(day_typed("t"), None);
        assert_eq!(day_typed("sam"), Some(0));
        assert_eq!(day_typed("m"), None);
        assert_eq!(kind_typed("TD"), Some(Kind::Tutorial));
        assert_eq!(kind_typed("lab"), Some(Kind::Lab));
        assert_eq!(kind_typed("cours"), Some(Kind::Lecture));
        assert_eq!(kind_typed("l"), None);
        assert_eq!(weeks_typed("odd"), Some(Weeks::Odd));
        assert_eq!(weeks_typed("pair"), Some(Weeks::Even));
    }

    #[test]
    fn a_row_says_its_first_wrong_cell() {
        let was = Class::default();
        let at = |c| read(&row(c), &was).err();
        assert_eq!(at(["", "8", "930", "Maths", "", "", ""]), Some(DAY));
        assert_eq!(at(["su", "", "930", "Maths", "", "", ""]), Some(FROM));
        assert_eq!(at(["su", "10", "930", "Maths", "", "", ""]), Some(TO));
        assert_eq!(at(["su", "930", "930", "Maths", "", "", ""]), Some(TO));
        assert_eq!(at(["su", "8", "930", " ", "", "", ""]), Some(SUBJECT));
        assert_eq!(at(["su", "8", "930", "Maths", "x", "", ""]), Some(KIND));
        assert_eq!(at(["su", "8", "930", "Maths", "", "", "x"]), Some(WEEKS));
        let c = read(
            &row(["su", "8", "930", " Maths ", "td", "A12", "odd"]),
            &was,
        )
        .unwrap();
        assert_eq!(
            (c.day, c.from.as_str(), c.to.as_str()),
            (1, "08:00", "09:30")
        );
        assert_eq!(
            (c.subject.as_str(), c.kind),
            ("Maths", Some(Kind::Tutorial))
        );
        for lang in LANGS {
            assert_eq!(read(&said(lang, &c), &was).as_ref(), Ok(&c));
        }
    }

    #[test]
    fn typing_stays_while_the_week_is_read_again() {
        Owner::new().set();
        let table = TableState::new();
        let class = |id: &str, subject: &str| Class {
            id: id.into(),
            day: 1,
            from: "08:00".into(),
            to: "09:30".into(),
            subject: subject.into(),
            ..Class::default()
        };
        let mut week = GroupWeek {
            sessions: vec![class("a", "Maths"), class("b", "Signals")],
            ..GroupWeek::default()
        };
        table.follow(Lang::En, &week);
        let key = table.rows.with_untracked(|r| r[0].key);
        table.change(key, |r| r.cells[SUBJECT] = "Maths 3".into());
        let new = table.add(Lang::En, &week.of);
        week.sessions = vec![class("a", "Maths"), class("c", "English")];
        table.follow(Lang::En, &week);
        let subjects = || {
            table.rows.with_untracked(|all| {
                all.iter()
                    .map(|r| r.cells[SUBJECT].clone())
                    .collect::<Vec<_>>()
            })
        };
        assert_eq!(subjects(), ["Maths 3", "English", ""]);
        // Not saved, the week shows it all the same.
        table.not_saved(key, "D-503".into());
        let mut shown = week.sessions.clone();
        table.over(&week.of, &mut shown);
        assert_eq!(shown[0].subject, "Maths 3");
        // Another group's week leaves it there, and the empty row goes.
        let other = GroupWeek {
            of: Group {
                level: "L2".into(),
                group: None,
            },
            ..GroupWeek::default()
        };
        table.follow(Lang::En, &other);
        assert_eq!(subjects(), ["Maths 3"]);
        assert_eq!(table.failed().as_deref(), Some("D-503"));
        assert!(new > key);
    }
}
