//! P1.15 Sessions and rooms (PC 453:10131, phone 58:3642): the default room, then the
//! sessions in order ("3 sessions", Add), each opening the session editor (PC 453:10378,
//! phone 58:3692): title, date, start, end, room ("Lab B12, instead of A103"), things to
//! prepare, Save and Delete the session. States: empty, delete session, saving, not saved;
//! room taken, end before start.
//!
//! P1.16 Date and time, variant A (R32; PC 453:20620, phone 58:3756): one sheet with the
//! month (previous and next, added in Figma 16 Dec), the days (the workshop's other session
//! days faint), Start and End; an end before the start says so and Done waits.
//!
//! Files come with uploads (P1.24) and Add a part with P1.23, as on the workshop editor.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::date::{Day, calendar_title, days_in_month, week_heads};
use wameedh_core::{ErrorCode, Lang};
use wameedh_supa::workshops::{Editor, RoomClash, WorkshopSession};

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, IconButton, ListCard, ListRow, RowEnd, SectionHeader, Select, SelectOption,
    Sheet, StateBlock, TextField,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};

/// Saving the list (default room and sessions).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListState {
    Idle,
    Saving,
    Failed(ErrorCode),
}

/// Saving one session from its editor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EditState {
    Idle,
    Saving,
    EndBeforeStart,
    Taken(String, RoomClash),
    Failed(ErrorCode),
}

/// Everything P1.15 edits, filled from the draft.
#[derive(Clone, Copy)]
pub struct SessionsForm {
    pub default_room: RwSignal<String>,
    pub sessions: RwSignal<Vec<WorkshopSession>>,
    /// Rooms already used, for the Room box.
    pub rooms: RwSignal<Vec<String>>,
    pub state: RwSignal<ListState>,
    /// The session open in the editor: `Some(None)` is a new one.
    pub editing: RwSignal<Option<Option<usize>>>,
    pub title: RwSignal<String>,
    pub day: RwSignal<String>,
    pub starts: RwSignal<String>,
    pub ends: RwSignal<String>,
    pub room: RwSignal<String>,
    pub prepare: RwSignal<String>,
    pub edit_state: RwSignal<EditState>,
    /// The session whose delete is being confirmed.
    pub deleting: RwSignal<Option<usize>>,
    /// The date and time sheet (P1.16).
    pub picker: RwSignal<bool>,
}

impl SessionsForm {
    pub fn new() -> Self {
        Self {
            default_room: RwSignal::new(String::new()),
            sessions: RwSignal::new(Vec::new()),
            rooms: RwSignal::new(Vec::new()),
            state: RwSignal::new(ListState::Idle),
            editing: RwSignal::new(None),
            title: RwSignal::new(String::new()),
            day: RwSignal::new(String::new()),
            starts: RwSignal::new(String::new()),
            ends: RwSignal::new(String::new()),
            room: RwSignal::new(String::new()),
            prepare: RwSignal::new(String::new()),
            edit_state: RwSignal::new(EditState::Idle),
            deleting: RwSignal::new(None),
            picker: RwSignal::new(false),
        }
    }

    pub fn fill(&self, e: &Editor) {
        self.default_room
            .set(e.default_room.clone().unwrap_or_default());
        self.sessions.set(e.sessions.clone());
        self.state.set(ListState::Idle);
    }

    /// Opens the editor on a session (or a new one), with its fields.
    pub fn open(&self, which: Option<usize>) {
        let s = which
            .and_then(|i| self.sessions.with_untracked(|v| v.get(i).cloned()))
            .unwrap_or_default();
        self.title.set(s.title.unwrap_or_default());
        self.day.set(s.day.unwrap_or_default());
        self.starts.set(s.starts.unwrap_or_default());
        self.ends.set(s.ends.unwrap_or_default());
        self.room.set(s.room.unwrap_or_default());
        self.prepare.set(s.prepare.unwrap_or_default());
        self.edit_state.set(EditState::Idle);
        self.editing.set(Some(which));
    }

    /// The session as the editor holds it.
    pub fn edited(&self) -> WorkshopSession {
        let id = self
            .editing
            .get_untracked()
            .flatten()
            .and_then(|i| {
                self.sessions
                    .with_untracked(|v| v.get(i).map(|s| s.id.clone()))
            })
            .unwrap_or_default();
        let opt = |s: RwSignal<String>| {
            let v = s.get_untracked().trim().to_string();
            (!v.is_empty()).then_some(v)
        };
        WorkshopSession {
            id,
            title: opt(self.title),
            day: opt(self.day),
            starts: opt(self.starts),
            ends: opt(self.ends),
            room: opt(self.room),
            prepare: opt(self.prepare),
        }
    }

    /// The list with the edited session in its place (or added at the end).
    pub fn with_edited(&self) -> Vec<WorkshopSession> {
        let mut v = self.sessions.get_untracked();
        let s = self.edited();
        match self.editing.get_untracked().flatten() {
            Some(i) if i < v.len() => v[i] = s,
            _ => v.push(s),
        }
        v
    }

    /// The editor's room, or the default when it has none: what the room check asks about.
    pub fn effective_room(&self) -> String {
        let r = self.room.get_untracked().trim().to_string();
        if r.is_empty() {
            self.default_room.get_untracked().trim().to_string()
        } else {
            r
        }
    }
}

impl Default for SessionsForm {
    fn default() -> Self {
        Self::new()
    }
}

/// "09:00" from "9:00", "900" or "0900"; nothing when it isn't a time of day.
pub fn clean_time(s: &str) -> Option<String> {
    let digits: String = s.chars().filter(char::is_ascii_digit).collect();
    let (h, m) = match (s.split_once(':'), digits.len()) {
        (Some((h, m)), _) => (h.trim().parse::<u32>().ok()?, m.trim().parse::<u32>().ok()?),
        (None, 1 | 2) => (digits.parse().ok()?, 0),
        (None, 3 | 4) => {
            let (h, m) = digits.split_at(digits.len() - 2);
            (h.parse().ok()?, m.parse().ok()?)
        }
        _ => return None,
    };
    (h < 24 && m < 60).then(|| format!("{h:02}:{m:02}"))
}

/// Whether an end comes after its start ("HH:MM", both set).
pub fn ends_after(start: &str, end: &str) -> bool {
    start.is_empty() || end.is_empty() || end > start
}

fn sep(lang: Lang) -> &'static str {
    if lang == Lang::Ar { "، " } else { ", " }
}

/// "Tue 8 Dec, 14:00 to 16:00, A103", "… Lab B12 (room changed)"; empty parts are left out.
pub fn session_line(lang: Lang, s: &WorkshopSession, default_room: &str) -> String {
    let mut parts = Vec::new();
    if let Some(d) = s.day.as_deref().and_then(Day::parse) {
        parts.push(d.short_with_weekday(lang));
    }
    match (s.starts.as_deref(), s.ends.as_deref()) {
        (Some(a), Some(b)) => {
            let mut x = FluentArgs::new();
            x.set("from", a.to_string());
            x.set("to", b.to_string());
            parts.push(t(lang, "ws-from-to", Some(&x)));
        }
        (Some(a), None) => parts.push(a.to_string()),
        _ => {}
    }
    let default_room = default_room.trim();
    match s.room.as_deref().map(str::trim) {
        Some(r) if !default_room.is_empty() && !r.eq_ignore_ascii_case(default_room) => {
            let mut x = FluentArgs::new();
            x.set("room", r.to_string());
            parts.push(t(lang, "ws-room-changed", Some(&x)));
        }
        Some(r) => parts.push(r.to_string()),
        None if !default_room.is_empty() => parts.push(default_room.to_string()),
        None => {}
    }
    parts.join(sep(lang))
}

fn session_name(lang: Lang, n: usize) -> String {
    let mut a = FluentArgs::new();
    a.set("n", n);
    t(lang, "ws-session-n", Some(&a))
}

/// The Room box: the rooms already used, then "Another room" to type one. For a session,
/// empty is the default room, and another room reads "Lab B12, instead of A103".
#[component]
fn RoomField(
    #[prop(into)] label: Signal<String>,
    value: RwSignal<String>,
    #[prop(into)] rooms: Signal<Vec<String>>,
    /// The workshop's default room, for a session's room.
    #[prop(optional, into)]
    default: Option<Signal<String>>,
    #[prop(optional, into)] disabled: Signal<bool>,
) -> impl IntoView {
    const OTHER: &str = "\u{1}other";
    let ui = expect_context::<Ui>();
    let known = move |v: &str| {
        let v = v.trim();
        v.is_empty()
            || rooms.with_untracked(|r| r.iter().any(|x| x.eq_ignore_ascii_case(v)))
            || default.is_some_and(|d| d.with_untracked(|d| d.eq_ignore_ascii_case(v)))
    };
    let start = value.get_untracked();
    let other = RwSignal::new(!known(&start));
    let pick = RwSignal::new(if other.get_untracked() {
        OTHER.to_string()
    } else {
        start
    });
    Effect::new(move |was: Option<String>| {
        let p = pick.get();
        if was.is_some_and(|w| w != p) {
            if p == OTHER {
                other.set(true);
                value.set(String::new());
            } else {
                other.set(false);
                value.set(p.clone());
            }
        }
        p
    });
    let options = Signal::derive(move || {
        let lang = ui.lang.get();
        let d = default
            .map(|d| d.get().trim().to_string())
            .unwrap_or_default();
        let mut v = Vec::new();
        if !d.is_empty() {
            v.push(SelectOption {
                value: String::new(),
                label: d.clone(),
            });
        }
        for r in rooms.get() {
            if !d.is_empty() && r.eq_ignore_ascii_case(&d) {
                continue;
            }
            let label = if d.is_empty() {
                r.clone()
            } else {
                let mut a = FluentArgs::new();
                a.set("room", r.clone());
                a.set("default", d.clone());
                t(lang, "ws-room-instead", Some(&a))
            };
            v.push(SelectOption { value: r, label });
        }
        v.push(SelectOption {
            value: OTHER.into(),
            label: t(lang, "ws-room-other", None),
        });
        v
    });
    let name = Signal::derive(move || t(ui.lang.get(), "ws-room-name", None));
    view! {
        <Select label=label options=options value=pick />
        <Show when=move || other.get()>
            <TextField label=name value=value disabled=disabled autocomplete="off" />
        </Show>
    }
}

/// A box that opens the date and time sheet (Date, Start, End).
#[component]
fn PickBox(
    #[prop(into)] label: Signal<String>,
    #[prop(into)] shown: Signal<String>,
    on_click: Callback<()>,
) -> impl IntoView {
    view! {
        <div class="field">
            <span class="field-label t-label">{label}</span>
            <button type="button" class="field-box field-select t-body" aria-label=label
                on:click=move |_| on_click.run(())>
                <span class="field-input">{shown}</span>
                <IconView icon=Icon::ChevronDown size=20 />
            </button>
        </div>
    }
}

/// P1.16 A: the month, the days, Start and End, Done.
#[component]
pub fn DateTimeSheet(
    open: RwSignal<bool>,
    day: RwSignal<String>,
    starts: RwSignal<String>,
    ends: RwSignal<String>,
    /// The workshop's other session days, shown faint.
    #[prop(into)]
    marked: Signal<Vec<String>>,
    /// Which time box is active when it opens: "start" or "end".
    focus: RwSignal<&'static str>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let d = RwSignal::new(String::new());
    let s = RwSignal::new(String::new());
    let e = RwSignal::new(String::new());
    let month = RwSignal::new(Day {
        year: 2026,
        month: 1,
        day: 1,
    });
    let tried = RwSignal::new(false);
    Effect::new(move |_| {
        if !open.get() {
            return;
        }
        d.set(day.get_untracked());
        s.set(starts.get_untracked());
        e.set(ends.get_untracked());
        tried.set(false);
        let shown = Day::parse(&day.get_untracked()).unwrap_or_else(|| {
            let now = js_sys::Date::new_0();
            Day {
                year: now.get_full_year() as i32,
                month: now.get_month() as u8 + 1,
                day: 1,
            }
        });
        month.set(shown.month_shift(0));
    });
    let wrong = Signal::derive(move || {
        let (a, b) = (
            clean_time(&s.get()).unwrap_or_default(),
            clean_time(&e.get()).unwrap_or_default(),
        );
        !ends_after(&a, &b)
    });
    let error = move || {
        wrong.get().then(|| {
            let mut a = FluentArgs::new();
            a.set("start", clean_time(&s.get()).unwrap_or_default());
            view! {
                <p class="form-message form-message-error t-label-regular" role="alert">
                    <IconView icon=Icon::Alert size=18 />
                    <span>{t(ui.lang.get(), "dt-end-before", Some(&a))}</span>
                </p>
            }
        })
    };
    let title = Signal::derive(move || calendar_title(month.get(), ui.lang.get()));
    let nav = ViewFn::from(move || {
        view! {
            <span class="dt-nav">
                <IconButton icon=Icon::ChevronStart label=tr("dt-prev")
                    on_click=Callback::new(move |_| month.update(|m| *m = m.month_shift(-1))) />
                <IconButton icon=Icon::Chevron label=tr("dt-next")
                    on_click=Callback::new(move |_| month.update(|m| *m = m.month_shift(1))) />
            </span>
        }
    });
    let grid = move || {
        let lang = ui.lang.get();
        let m = month.get();
        let lead = (m.weekday() + 1) % 7;
        let heads = week_heads(lang)
            .iter()
            .map(|h| view! { <span class="dt-head t-caption">{*h}</span> })
            .collect_view();
        let blanks = (0..lead)
            .map(|_| view! { <span aria-hidden="true"></span> })
            .collect_view();
        let days = (1..=days_in_month(m.year, m.month))
            .map(|n| {
                let iso = Day { day: n, ..m }.iso();
                let faint = marked.with(|v| v.contains(&iso));
                let iso2 = iso.clone();
                view! {
                    <button type="button" class="dt-day t-body"
                        class:dt-day-on=move || d.with(|x| *x == iso)
                        class:dt-day-faint=faint
                        aria-pressed=move || if d.with(|x| *x == iso2) { "true" } else { "false" }
                        on:click={
                            let iso = Day { day: n, ..m }.iso();
                            move |_| d.set(iso.clone())
                        }>
                        {n}
                    </button>
                }
            })
            .collect_view();
        view! { <div class="dt-grid">{heads}{blanks}{days}</div> }
    };
    let time_box = move |which: &'static str, label: &'static str, v: RwSignal<String>| {
        view! {
            <label class="dt-time" class:dt-time-on=move || focus.get() == which>
                <span class="t-caption dt-time-label">{tr(label)}</span>
                <input class="dt-time-input t-code-large" inputmode="numeric" autocomplete="off"
                    maxlength="5" prop:value=move || v.get()
                    on:focus=move |_| focus.set(which)
                    on:input=move |ev| v.set(event_target_value(&ev))
                    on:blur=move |_| if let Some(c) = clean_time(&v.get_untracked()) { v.set(c) } />
            </label>
        }
    };
    let done = Callback::new(move |_| {
        tried.set(true);
        let (a, b) = (
            clean_time(&s.get_untracked()).unwrap_or_default(),
            clean_time(&e.get_untracked()).unwrap_or_default(),
        );
        if !ends_after(&a, &b) {
            return;
        }
        day.set(d.get_untracked());
        starts.set(a);
        ends.set(b);
        open.set(false);
    });
    view! {
        <Sheet open=open title=title form=true tall=true title_end=nav
            actions=Box::new(move || view! {
                <Button label=tr("dt-done") disabled=wrong on_click=done />
            }.into_any())>
            <div class="dt">
                {error}
                {grid}
                <div class="dt-times">
                    {time_box("start", "ws-start", s)}
                    {time_box("end", "ws-end", e)}
                </div>
            </div>
        </Sheet>
    }
}

/// The P1.15 pane: the list, or the session editor when one is open.
#[component]
pub fn Sessions(
    form: SessionsForm,
    phone: bool,
    can_edit: bool,
    on_save: Callback<()>,
    on_save_session: Callback<()>,
    on_delete: Callback<()>,
    on_back: Callback<()>,
) -> impl IntoView {
    view! {
        <Show when=move || form.editing.with(Option::is_some)
            fallback=move || view! {
                <SessionList form=form phone=phone can_edit=can_edit on_save=on_save on_back=on_back />
            }>
            <SessionEditor form=form phone=phone can_edit=can_edit on_save=on_save_session />
        </Show>
        <DeleteSessionSheet form=form on_delete=on_delete />
    }
}

fn failed_banner(lang: Lang, code: ErrorCode) -> impl IntoView {
    let mut a = FluentArgs::new();
    a.set("code", code.as_str());
    view! {
        <p class="form-message form-message-error t-label-regular" role="alert">
            <IconView icon=Icon::Alert size=18 /><span>{t(lang, "wb-failed", Some(&a))}</span>
        </p>
    }
}

#[component]
fn SessionList(
    form: SessionsForm,
    phone: bool,
    can_edit: bool,
    on_save: Callback<()>,
    on_back: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let banner = move || match form.state.get() {
        ListState::Failed(code) => Some(failed_banner(ui.lang.get(), code)),
        _ => None,
    };
    let add = Callback::new(move |_| form.open(None));
    let count = Signal::derive(move || {
        let mut a = FluentArgs::new();
        a.set("n", form.sessions.with(Vec::len));
        t(ui.lang.get(), "ws-count", Some(&a))
    });
    let rows = move || {
        let lang = ui.lang.get();
        let default_room = form.default_room.get();
        let list = form.sessions.get();
        if list.is_empty() {
            return view! {
                <SectionHeader title=tr("ws-sessions") />
                <StateBlock icon=Icon::Workshop title=tr("ws-empty") body=tr("ws-empty-body")
                    action=Box::new(move || view! {
                        <Button label=tr("ws-add-first") kind=ButtonKind::Secondary on_click=add />
                    }.into_any()) />
            }
            .into_any();
        }
        let items = list
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let mut a = FluentArgs::new();
                a.set("n", i + 1);
                a.set(
                    "title",
                    s.title.clone().unwrap_or_else(|| session_name(lang, i + 1)),
                );
                let title = t(lang, "ws-row", Some(&a));
                let line = session_line(lang, s, &default_room);
                view! {
                    <ListRow title=title caption=line end=RowEnd::Chevron
                        on_click=Callback::new(move |_| form.open(Some(i))) />
                }
            })
            .collect_view();
        view! {
            {if can_edit {
                view! { <SectionHeader title=count action=tr("ws-add") on_action=add /> }.into_any()
            } else {
                view! { <SectionHeader title=count /> }.into_any()
            }}
            <ListCard>{items}</ListCard>
        }
        .into_any()
    };
    let busy = Signal::derive(move || form.state.get() == ListState::Saving);
    view! {
        <div class="wb ws" class:wb-phone=phone>
            {phone.then(|| view! {
                <nav class="auth-nav give-nav">
                    <IconButton icon=Icon::Back label=tr("go-back") on_click=on_back />
                </nav>
            })}
            <h2 class="t-large-title wb-title">{tr("ws-title")}</h2>
            {banner}
            <RoomField label=tr("ws-default-room") value=form.default_room rooms=form.rooms
                disabled=Signal::stored(!can_edit) />
            {rows}
            {can_edit.then(|| view! {
                <div class:wb-save=!phone class:wb-bar=phone>
                    <Button label=tr("wb-save") busy=busy on_click=on_save />
                </div>
            })}
        </div>
    }
}

#[component]
fn SessionEditor(
    form: SessionsForm,
    phone: bool,
    can_edit: bool,
    on_save: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let which = form.editing.get_untracked().flatten();
    let number = which.map_or_else(|| form.sessions.with_untracked(Vec::len) + 1, |i| i + 1);
    let heading = Signal::derive(move || session_name(ui.lang.get(), number));
    let picker = form.picker;
    // Figma draws the sheet with End being set (453:20620); opened from a box, that box.
    let focus = RwSignal::new(if picker.get_untracked() {
        "end"
    } else {
        "start"
    });
    let open_picker = move |f: &'static str| {
        Callback::new(move |_| {
            focus.set(f);
            picker.set(true)
        })
    };
    let marked = Signal::derive(move || {
        form.sessions.with(|v| {
            v.iter()
                .enumerate()
                .filter(|(i, _)| Some(*i) != which)
                .filter_map(|(_, s)| s.day.clone())
                .collect::<Vec<_>>()
        })
    });
    let day_shown = Signal::derive(move || {
        Day::parse(&form.day.get())
            .map(|d| d.short_with_weekday(ui.lang.get()))
            .unwrap_or_default()
    });
    // Changing the time or the room clears what the last save said about them.
    Effect::new(move |was: Option<(String, String, String, String)>| {
        let now = (
            form.day.get(),
            form.starts.get(),
            form.ends.get(),
            form.room.get(),
        );
        if was.is_some_and(|w| w != now)
            && matches!(
                form.edit_state.get_untracked(),
                EditState::EndBeforeStart | EditState::Taken(..)
            )
        {
            form.edit_state.set(EditState::Idle);
        }
        now
    });
    let banner = move || {
        let lang = ui.lang.get();
        let text = match form.edit_state.get() {
            EditState::EndBeforeStart => {
                let mut a = FluentArgs::new();
                a.set("start", form.starts.get());
                t(lang, "ws-end-before", Some(&a))
            }
            EditState::Taken(room, c) => {
                let mut a = FluentArgs::new();
                a.set("room", room);
                a.set("day", day_shown.get());
                a.set("from", c.starts);
                a.set("to", c.ends);
                a.set("by", c.name);
                t(lang, "ws-taken", Some(&a))
            }
            EditState::Failed(code) => return Some(failed_banner(lang, code).into_any()),
            _ => return None,
        };
        Some(
            view! {
                <p class="form-message form-message-error t-label-regular" role="alert">
                    <IconView icon=Icon::Alert size=18 /><span>{text}</span>
                </p>
            }
            .into_any(),
        )
    };
    let save = Callback::new(move |_| {
        if form.edit_state.get_untracked() == EditState::Saving {
            return;
        }
        if !ends_after(&form.starts.get_untracked(), &form.ends.get_untracked()) {
            form.edit_state.set(EditState::EndBeforeStart);
            return;
        }
        on_save.run(());
    });
    let busy = Signal::derive(move || form.edit_state.get() == EditState::Saving);
    let disabled = Signal::stored(!can_edit);
    view! {
        <div class="wb ws" class:wb-phone=phone>
            {phone.then(|| view! {
                <nav class="auth-nav give-nav">
                    <IconButton icon=Icon::Back label=tr("go-back")
                        on_click=Callback::new(move |_| form.editing.set(None)) />
                </nav>
            })}
            <h2 class="t-large-title wb-title">{heading}</h2>
            {banner}
            <form class="wb-form" on:submit=move |ev| { ev.prevent_default(); save.run(()) }>
                <TextField label=tr("ws-title-field") value=form.title disabled=disabled autocomplete="off" />
                <div class="ws-when">
                    <PickBox label=tr("ws-date") shown=day_shown on_click=open_picker("start") />
                    <PickBox label=tr("ws-start") shown=form.starts on_click=open_picker("start") />
                    <PickBox label=tr("ws-end") shown=form.ends on_click=open_picker("end") />
                </div>
                <RoomField label=tr("ws-room") value=form.room rooms=form.rooms
                    default=form.default_room disabled=disabled />
                <TextField label=tr("ws-prepare") value=form.prepare disabled=disabled autocomplete="off" />
            </form>
            {can_edit.then(|| view! {
                <div class:wb-save=!phone class:ws-actions=!phone class:wb-bar=phone>
                    <Button label=tr("wb-save") busy=busy on_click=save />
                    {which.map(|i| view! {
                        <Button label=tr("ws-delete") kind=ButtonKind::Quiet
                            on_click=Callback::new(move |_| form.deleting.set(Some(i))) />
                    })}
                </div>
            })}
            <DateTimeSheet open=picker day=form.day starts=form.starts ends=form.ends
                marked=marked focus=focus />
        </div>
    }
}

/// "Delete session 3?" (453:10900): the session goes from the list and the list is saved.
#[component]
fn DeleteSessionSheet(form: SessionsForm, on_delete: Callback<()>) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let open = RwSignal::new(false);
    Effect::new(move |_| {
        let want = form.deleting.get().is_some();
        if open.get_untracked() != want {
            open.set(want);
        }
    });
    Effect::new(move |_| {
        if !open.get() && form.deleting.with_untracked(Option::is_some) {
            form.deleting.set(None);
        }
    });
    let title = Signal::derive(move || {
        let mut a = FluentArgs::new();
        a.set("n", form.deleting.get().map_or(0, |i| i + 1));
        t(ui.lang.get(), "ws-delete-title", Some(&a))
    });
    let busy = Signal::derive(move || form.state.get() == ListState::Saving);
    view! {
        <Sheet open=open title=title body=tr("ws-delete-body") form=true confirm_dialog=true actions_start=true
            actions=Box::new(move || view! {
                <Button label=tr("ws-keep") kind=ButtonKind::Quiet on_click=Callback::new(move |_| open.set(false)) />
                <Button label=tr("ws-delete") kind=ButtonKind::Destructive busy=busy on_click=on_delete />
            }.into_any()) />
    }
}

/// `#ws-{full,empty,delete,saving,notsaved}`, `#wse-{full,taken,endbefore,saving}` and
/// `#wdt-{full,endbefore}`: Figma's Embedded Systems.
#[cfg(debug_assertions)]
pub fn sample(form: &SessionsForm, state: &str) {
    let s =
        |title: &str, day: &str, starts: &str, ends: &str, room: Option<&str>| WorkshopSession {
            id: day.into(),
            title: Some(title.into()),
            day: Some(day.into()),
            starts: Some(starts.into()),
            ends: Some(ends.into()),
            room: room.map(str::to_string),
            prepare: None,
        };
    let mut third = s(
        "A small project, then your certificate",
        "2026-12-13",
        "14:00",
        "17:00",
        Some("Lab B12"),
    );
    third.prepare = Some("Charge your laptop; boards are lent at the door.".into());
    form.default_room.set("A103".into());
    form.rooms
        .set(vec!["A103".into(), "Lab B12".into(), "B204".into()]);
    form.sessions.set(if state == "empty" {
        Vec::new()
    } else {
        vec![
            s(
                "Blink: GPIO, clocks and your first program",
                "2026-12-08",
                "14:00",
                "16:00",
                None,
            ),
            s(
                "I2C and reading a temperature sensor",
                "2026-12-10",
                "14:00",
                "16:00",
                None,
            ),
            third,
        ]
    });
    match state {
        "delete" => form.deleting.set(Some(2)),
        "saving" => form.state.set(ListState::Saving),
        "notsaved" => form.state.set(ListState::Failed(ErrorCode::D500)),
        _ => {}
    }
}

#[cfg(debug_assertions)]
pub fn sample_editor(form: &SessionsForm, state: &str) {
    sample(form, "full");
    form.open(Some(2));
    match state {
        "taken" => form.edit_state.set(EditState::Taken(
            "A103".into(),
            RoomClash {
                name: "Robotics team meeting".into(),
                starts: "14:00".into(),
                ends: "16:00".into(),
            },
        )),
        "endbefore" => form.edit_state.set(EditState::EndBeforeStart),
        // P1.16: the sheet open on the third session's day; its end before its start.
        "picker" => form.picker.set(true),
        "pickerwrong" => {
            form.ends.set("13:00".into());
            form.picker.set(true);
        }
        "saving" => form.edit_state.set(EditState::Saving),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times_are_cleaned() {
        assert_eq!(clean_time("9:00").as_deref(), Some("09:00"));
        assert_eq!(clean_time("1400").as_deref(), Some("14:00"));
        assert_eq!(clean_time("930").as_deref(), Some("09:30"));
        assert_eq!(clean_time("16").as_deref(), Some("16:00"));
        assert_eq!(clean_time("25:00"), None);
        assert_eq!(clean_time("soon"), None);
        assert!(ends_after("14:00", "17:00"));
        assert!(!ends_after("14:00", "14:00"));
        assert!(ends_after("", "10:00"));
    }
}
