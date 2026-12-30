//! P1.15 Sessions and rooms (PC 453:10131, phone 58:3642): the default room, then the
//! sessions in order ("3 sessions", Add), each opening the session editor (PC 453:10378,
//! phone 58:3692): title, date, start, end, room ("Lab B12, instead of A103"), things to
//! prepare, Save and Delete the session. States: empty, delete session, saving, not saved;
//! room taken, end before start.
//!
//! P1.16 Date and time, variant A (R32; PC 453:20620, phone 58:3756, the clock 756:203):
//! one sheet with Date, Start and End boxes. Date shows the month (previous and next) and
//! its days, the workshop's other session days faint; Start and End show a 24-hour clock
//! (13 to 23 outside, 00 to 12 inside), then its minutes, with the other time's hand faint
//! and the length under it ("3 hours"). Times can be typed in their boxes too. An end
//! before the start says so and Done waits.
//!
//! Rooms are typed (759:4689): the rooms already used are offered under the box.
//!
//! P1.17 Groups (16 Dec): under the sessions, "Split into groups" or the groups with Add
//! (758:1157); the group editor (758:868): name, room, seats (private), times the same as
//! the sessions or its own; a group's session (792:461): its own day, time and room, or
//! back to the session's. Rooms are checked for every group's every session.
//!
//! Under its fields, a session's text and files (`session_files`), which who was only asked
//! for the session content edits alone.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::date::{Day, calendar_title, days_in_month, week_heads};
use wameedh_core::{ErrorCode, Lang};
use wameedh_supa::workshops::{Editor, GroupTime, RoomClash, WorkshopGroup, WorkshopSession};

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, ChoiceGroup, ChoiceOption, IconButton, ListCard, ListRow, RowEnd,
    SectionHeader, Sheet, StateBlock, TextField,
};
use crate::i18n::{Sentences, t};
use crate::icons::{Icon, IconView};
use crate::screens::session_files::{ContentForm, SessionContent, SessionFiles};
use crate::screens::tickets::today;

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
    /// The room, the day (as 2026-12-13) and who has it.
    Taken(String, String, RoomClash),
    Failed(ErrorCode),
}

/// Everything P1.15 edits, filled from the draft.
#[derive(Clone, Copy)]
pub struct SessionsForm {
    pub default_room: RwSignal<String>,
    pub sessions: RwSignal<Vec<WorkshopSession>>,
    /// How many accepted people get a note when a session or a group goes.
    pub told: RwSignal<u32>,
    /// Rooms already used, for the Room box.
    pub rooms: RwSignal<Vec<String>>,
    pub state: RwSignal<ListState>,
    /// The session open in the editor: `Some(None)` is a new one.
    pub editing: RwSignal<Option<Option<usize>>>,
    pub title: RwSignal<String>,
    pub day: RwSignal<String>,
    /// The last day, when the session lasts several (17 Dec); empty for one day.
    pub ends_day: RwSignal<String>,
    pub starts: RwSignal<String>,
    pub ends: RwSignal<String>,
    pub room: RwSignal<String>,
    pub prepare: RwSignal<String>,
    pub edit_state: RwSignal<EditState>,
    /// The session whose delete is being confirmed.
    pub deleting: RwSignal<Option<usize>>,
    /// The date and time sheet (P1.16).
    pub picker: RwSignal<bool>,
    /// Its text and files.
    pub content: ContentForm,
    /// P1.17: the groups, and the one open in the group editor (`Some(None)` a new one).
    pub groups: RwSignal<Vec<WorkshopGroup>>,
    pub group: RwSignal<Option<Option<usize>>>,
    pub g_name: RwSignal<String>,
    pub g_room: RwSignal<String>,
    pub g_seats: RwSignal<String>,
    /// "same" or "own".
    pub g_times_kind: RwSignal<String>,
    pub g_times: RwSignal<Vec<GroupTime>>,
    pub g_state: RwSignal<EditState>,
    pub g_deleting: RwSignal<bool>,
    /// The session open for this group (its index), and its fields.
    pub g_session: RwSignal<Option<usize>>,
    pub gs_day: RwSignal<String>,
    pub gs_starts: RwSignal<String>,
    pub gs_ends: RwSignal<String>,
    pub gs_room: RwSignal<String>,
    pub gs_picker: RwSignal<bool>,
}

impl SessionsForm {
    pub fn new() -> Self {
        Self {
            default_room: RwSignal::new(String::new()),
            sessions: RwSignal::new(Vec::new()),
            told: RwSignal::new(0),
            rooms: RwSignal::new(Vec::new()),
            state: RwSignal::new(ListState::Idle),
            editing: RwSignal::new(None),
            title: RwSignal::new(String::new()),
            day: RwSignal::new(String::new()),
            ends_day: RwSignal::new(String::new()),
            starts: RwSignal::new(String::new()),
            ends: RwSignal::new(String::new()),
            room: RwSignal::new(String::new()),
            prepare: RwSignal::new(String::new()),
            edit_state: RwSignal::new(EditState::Idle),
            deleting: RwSignal::new(None),
            picker: RwSignal::new(false),
            content: ContentForm::new(),
            groups: RwSignal::new(Vec::new()),
            group: RwSignal::new(None),
            g_name: RwSignal::new(String::new()),
            g_room: RwSignal::new(String::new()),
            g_seats: RwSignal::new(String::new()),
            g_times_kind: RwSignal::new("same".into()),
            g_times: RwSignal::new(Vec::new()),
            g_state: RwSignal::new(EditState::Idle),
            g_deleting: RwSignal::new(false),
            g_session: RwSignal::new(None),
            gs_day: RwSignal::new(String::new()),
            gs_starts: RwSignal::new(String::new()),
            gs_ends: RwSignal::new(String::new()),
            gs_room: RwSignal::new(String::new()),
            gs_picker: RwSignal::new(false),
        }
    }

    pub fn fill(&self, e: &Editor) {
        self.default_room
            .set(e.default_room.clone().unwrap_or_default());
        self.sessions.set(e.sessions.clone());
        self.groups.set(e.groups.clone());
        self.told.set(e.told);
        self.content.limits.set(e.limits);
        self.state.set(ListState::Idle);
    }

    /// Opens the editor on a session (or a new one), with its fields.
    pub fn open(&self, which: Option<usize>) {
        let s = which
            .and_then(|i| self.sessions.with_untracked(|v| v.get(i).cloned()))
            .unwrap_or_default();
        self.title.set(s.title.unwrap_or_default());
        self.day.set(s.day.unwrap_or_default());
        self.ends_day.set(s.ends_day.unwrap_or_default());
        self.starts.set(s.starts.unwrap_or_default());
        self.ends.set(s.ends.unwrap_or_default());
        self.room.set(
            s.room
                .unwrap_or_else(|| self.default_room.get_untracked().trim().to_string()),
        );
        self.prepare.set(s.prepare.unwrap_or_default());
        self.content.fill(s.body, s.files);
        self.edit_state.set(EditState::Idle);
        self.editing.set(Some(which));
    }

    /// The last day when it's after the first: a last day on the first is one day.
    pub fn last_day(&self) -> Option<String> {
        let first = Day::parse(&self.day.get_untracked())?;
        Day::parse(&self.ends_day.get_untracked())
            .filter(|d| *d > first)
            .map(Day::iso)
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
            ends_day: self.last_day(),
            starts: opt(self.starts),
            ends: opt(self.ends),
            // The default room is no room of its own.
            room: opt(self.room)
                .filter(|r| !r.eq_ignore_ascii_case(self.default_room.get_untracked().trim())),
            prepare: opt(self.prepare),
            body: self.content.text(),
            files: Some(self.content.attached()),
        }
    }

    /// The sessions as they are saved when none is edited: their texts and files stay what
    /// they are, whoever wrote them meanwhile.
    pub fn bare(&self) -> Vec<WorkshopSession> {
        let mut v = self.sessions.get_untracked();
        for s in &mut v {
            s.body = None;
            s.files = None;
        }
        v
    }

    /// The list with the edited session in its place (or added at the end).
    pub fn with_edited(&self) -> Vec<WorkshopSession> {
        let mut v = self.bare();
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

impl SessionsForm {
    /// "Group A", "Group B"… for the group at this place.
    fn group_name(lang: Lang, at: usize) -> String {
        let mut a = FluentArgs::new();
        a.set("letter", char::from(b'A' + (at % 26) as u8).to_string());
        t(lang, "wg-group-n", Some(&a))
    }

    /// Opens the group editor on a group, or a new one: with no groups yet, "Split into
    /// groups" makes the workshop group A in the default room and opens group B.
    pub fn open_group(&self, lang: Lang, which: Option<usize>) {
        let n = self.groups.with_untracked(Vec::len);
        let g = which
            .and_then(|i| self.groups.with_untracked(|v| v.get(i).cloned()))
            .unwrap_or_else(|| WorkshopGroup {
                name: Self::group_name(lang, if n == 0 { 1 } else { n }),
                ..WorkshopGroup::default()
            });
        self.g_name.set(g.name);
        self.g_room.set(g.room.unwrap_or_default());
        self.g_seats
            .set(g.seats.map(|s| s.to_string()).unwrap_or_default());
        self.g_times_kind
            .set(if g.times.is_empty() { "same" } else { "own" }.to_string());
        self.g_times.set(g.times);
        self.g_state.set(EditState::Idle);
        self.g_session.set(None);
        self.group.set(Some(which));
    }

    /// The group as its editor holds it.
    pub fn edited_group(&self) -> WorkshopGroup {
        let id = self
            .group
            .get_untracked()
            .flatten()
            .and_then(|i| {
                self.groups
                    .with_untracked(|v| v.get(i).map(|g| g.id.clone()))
            })
            .unwrap_or_default();
        let room = self.g_room.get_untracked().trim().to_string();
        WorkshopGroup {
            id,
            name: self.g_name.get_untracked().trim().to_string(),
            seats: self
                .g_seats
                .get_untracked()
                .trim()
                .parse()
                .ok()
                .filter(|n| *n > 0),
            room: (!room.is_empty()).then_some(room),
            times: if self.g_times_kind.get_untracked() == "own" {
                self.g_times.get_untracked()
            } else {
                Vec::new()
            },
            ..WorkshopGroup::default()
        }
    }

    /// The groups with the edited one in its place, or added; the first split also adds
    /// group A in the default room.
    pub fn groups_with_edited(&self, lang: Lang) -> Vec<WorkshopGroup> {
        let mut v = self.groups.get_untracked();
        let g = self.edited_group();
        match self.group.get_untracked().flatten() {
            Some(i) if i < v.len() => v[i] = g,
            _ => {
                if v.is_empty() {
                    let room = self.default_room.get_untracked().trim().to_string();
                    v.push(WorkshopGroup {
                        name: Self::group_name(lang, 0),
                        room: (!room.is_empty()).then_some(room),
                        ..WorkshopGroup::default()
                    });
                }
                v.push(g)
            }
        }
        v
    }

    /// Where and when a group has a session: its own time and room, else the group's
    /// room, else the session's, else the default room.
    pub fn slot(&self, g: &WorkshopGroup, s: &WorkshopSession) -> WorkshopSession {
        let own = g.time(&s.id);
        let pick = |o: Option<&Option<String>>, base: &Option<String>| {
            o.and_then(Clone::clone).or_else(|| base.clone())
        };
        let default = self.default_room.get_untracked().trim().to_string();
        WorkshopSession {
            id: s.id.clone(),
            title: s.title.clone(),
            day: pick(own.map(|t| &t.day), &s.day),
            ends_day: s.ends_day.clone(),
            starts: pick(own.map(|t| &t.starts), &s.starts),
            ends: pick(own.map(|t| &t.ends), &s.ends),
            room: own
                .and_then(|t| t.room.clone())
                .or_else(|| g.room.clone())
                .or_else(|| s.room.clone())
                .or_else(|| (!default.is_empty()).then_some(default)),
            prepare: None,
            body: None,
            files: None,
        }
    }

    /// Opens one session for the group being edited.
    pub fn open_group_session(&self, i: usize) {
        let Some(s) = self.sessions.with_untracked(|v| v.get(i).cloned()) else {
            return;
        };
        let g = WorkshopGroup {
            times: self.g_times.get_untracked(),
            ..self.edited_group()
        };
        let slot = self.slot(&g, &s);
        self.gs_day.set(slot.day.unwrap_or_default());
        self.gs_starts.set(slot.starts.unwrap_or_default());
        self.gs_ends.set(slot.ends.unwrap_or_default());
        self.gs_room.set(slot.room.unwrap_or_default());
        self.g_state.set(EditState::Idle);
        self.g_session.set(Some(i));
    }

    /// The group's times with the open session's own day, time and room in them: only
    /// what differs from the session (and, for the room, from the group's).
    pub fn with_group_session(&self, back_to_session: bool) -> Vec<GroupTime> {
        let mut times = self.g_times.get_untracked();
        let Some(s) = self
            .g_session
            .get_untracked()
            .and_then(|i| self.sessions.with_untracked(|v| v.get(i).cloned()))
        else {
            return times;
        };
        times.retain(|t| t.session != s.id);
        if back_to_session {
            return times;
        }
        let differs = |v: RwSignal<String>, base: &Option<String>| {
            let v = v.get_untracked().trim().to_string();
            (!v.is_empty() && Some(&v) != base.as_ref()).then_some(v)
        };
        let g_room = self.g_room.get_untracked().trim().to_string();
        let base_room = if g_room.is_empty() {
            s.room
                .clone()
                .or_else(|| Some(self.default_room.get_untracked().trim().to_string()))
        } else {
            Some(g_room)
        };
        let t = GroupTime {
            session: s.id.clone(),
            day: differs(self.gs_day, &s.day),
            starts: differs(self.gs_starts, &s.starts),
            ends: differs(self.gs_ends, &s.ends),
            room: own_room(self.gs_room.get_untracked().trim(), base_room.as_deref()),
        };
        if t.day.is_some() || t.starts.is_some() || t.ends.is_some() || t.room.is_some() {
            times.push(t);
        }
        times
    }

    /// Two groups of this workshop in one room at once: the first, as the room check says it.
    pub fn group_clash(
        &self,
        groups: &[WorkshopGroup],
        name: &str,
    ) -> Option<(String, String, RoomClash)> {
        let sessions = self.sessions.get_untracked();
        let slots: Vec<(usize, WorkshopSession)> = groups
            .iter()
            .enumerate()
            .flat_map(|(gi, _)| sessions.iter().map(move |s| (gi, s)))
            .map(|(gi, s)| (gi, self.slot(&groups[gi], s)))
            .collect();
        for (i, (ga, a)) in slots.iter().enumerate() {
            for (gb, b) in &slots[i + 1..] {
                if ga == gb {
                    continue;
                }
                let (Some(ra), Some(rb), Some(da), Some(db)) = (&a.room, &b.room, &a.day, &b.day)
                else {
                    continue;
                };
                let (Some(sa), Some(ea), Some(sb), Some(eb)) =
                    (&a.starts, &a.ends, &b.starts, &b.ends)
                else {
                    continue;
                };
                if ra.trim().eq_ignore_ascii_case(rb.trim()) && da == db && sa < eb && sb < ea {
                    return Some((
                        ra.clone(),
                        da.clone(),
                        RoomClash {
                            name: name.to_string(),
                            group: Some(groups[*gb].name.clone()),
                            starts: sb.clone(),
                            ends: eb.clone(),
                        },
                    ));
                }
            }
        }
        None
    }
}

/// A room typed for a group's session: none when it is the one it would have anyway.
fn own_room(room: &str, base: Option<&str>) -> Option<String> {
    (!room.is_empty() && !base.is_some_and(|b| b.trim().eq_ignore_ascii_case(room)))
        .then(|| room.to_string())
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
    let first = s.day.as_deref().and_then(Day::parse);
    let last = s.ends_day.as_deref().and_then(Day::parse);
    match (first, last) {
        // Over several days: "Sun 6 Dec to Tue 8 Dec".
        (Some(a), Some(b)) if b > a => {
            let mut x = FluentArgs::new();
            x.set("from", a.short_with_weekday(lang));
            x.set("to", b.short_with_weekday(lang));
            parts.push(t(lang, "wh-span", Some(&x)));
        }
        (Some(a), _) => parts.push(a.short_with_weekday(lang)),
        _ => {}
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

/// The Room box (759:4689): typed, with the rooms already used that match offered under
/// it while typing.
#[component]
fn RoomField(
    #[prop(into)] label: Signal<String>,
    value: RwSignal<String>,
    #[prop(into)] rooms: Signal<Vec<String>>,
    #[prop(optional, into)] disabled: Signal<bool>,
) -> impl IntoView {
    // Offered only once the room is being typed, not when the editor opens on it.
    let typing = RwSignal::new(false);
    let picked = RwSignal::new(false);
    Effect::new(move |was: Option<String>| {
        let v = value.get();
        if was.is_some_and(|w| w != v) {
            typing.set(!picked.get_untracked());
            picked.set(false);
        }
        v
    });
    let offered = move || {
        let q = value.get().trim().to_lowercase();
        if q.is_empty() || !typing.get() {
            return Vec::new();
        }
        rooms
            .get()
            .into_iter()
            .filter(|r| {
                let r = r.to_lowercase();
                r.contains(&q) && r != q
            })
            .take(5)
            .collect::<Vec<_>>()
    };
    view! {
        <TextField label=label value=value disabled=disabled autocomplete="off" />
        {move || {
            let list = offered();
            (!list.is_empty()).then(|| {
                let rows = list
                    .into_iter()
                    .map(|r| {
                        let r2 = r.clone();
                        view! {
                            <ListRow title=r end=RowEnd::Nothing
                                on_click=Callback::new(move |_| {
                                    picked.set(true);
                                    typing.set(false);
                                    value.set(r2.clone());
                                }) />
                        }
                    })
                    .collect_view();
                view! { <div class="ws-rooms"><ListCard>{rows}</ListCard></div> }
            })
        }}
    }
}

/// A box that opens the date and time sheet (Date, Start, End).
#[component]
pub(crate) fn PickBox(
    #[prop(into)] label: Signal<String>,
    #[prop(into)] shown: Signal<String>,
    #[prop(optional, into)] disabled: Signal<bool>,
    on_click: Callback<()>,
) -> impl IntoView {
    view! {
        <div class="field">
            <span class="field-label t-label">{label}</span>
            <button type="button" class="field-box field-select t-body" aria-label=label disabled=disabled
                on:click=move |_| on_click.run(())>
                <span class="field-input">{shown}</span>
                <IconView icon=Icon::ChevronDown size=20 />
            </button>
        </div>
    }
}

/// Hours and minutes of "HH:MM".
fn hm(v: &str) -> Option<(u32, u32)> {
    let c = clean_time(v)?;
    Some((c[..2].parse().ok()?, c[3..].parse().ok()?))
}

/// "3 hours", "1 hour 30 minutes", "45 minutes": the time between a start and an end.
pub fn length(lang: Lang, start: &str, end: &str) -> Option<String> {
    let ((sh, sm), (eh, em)) = (hm(start)?, hm(end)?);
    let (a, b) = (sh * 60 + sm, eh * 60 + em);
    if b <= a {
        return None;
    }
    let (h, m) = ((b - a) / 60, (b - a) % 60);
    let mut x = FluentArgs::new();
    x.set("h", h);
    x.set("m", m);
    let key = match (h, m) {
        (_, 0) => "dt-hours",
        (0, _) => "dt-minutes",
        _ => "dt-hours-minutes",
    };
    Some(t(lang, key, Some(&x)))
}

/// Where a number sits on the dial (272 across): `at` of 12 around, `r` from the middle.
fn dial_spot(at: u32, r: f64) -> (f64, f64) {
    let a = f64::from(at) * std::f64::consts::PI / 6.0;
    (136.0 + r * a.sin(), 136.0 - r * a.cos())
}
const OUTER: f64 = 108.0;
const INNER: f64 = 70.0;

/// Where an hour sits: 12 to 23 outside (12 at the top), 00 to 11 inside.
fn hour_spot(h: u32) -> (f64, f64) {
    if h >= 12 {
        dial_spot(h - 12, OUTER)
    } else {
        dial_spot(h, INNER)
    }
}

/// P1.16's clock (756:203): the hours, then the minutes by 5; the other time's hand faint.
#[component]
fn Clock(
    value: RwSignal<String>,
    #[prop(into)] faint: Signal<String>,
    minutes: RwSignal<bool>,
    #[prop(into)] label: Signal<String>,
    on_minute: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let hand = move || {
        let (h, m) = hm(&value.get())?;
        Some(if minutes.get() {
            dial_spot(m / 5, OUTER)
        } else {
            hour_spot(h)
        })
    };
    let faint_hand = move || {
        if minutes.get() {
            return None;
        }
        hm(&faint.get()).map(|(h, _)| hour_spot(h))
    };
    let line = |p: Option<(f64, f64)>, class: &'static str| {
        // The hand stops at the edge of its number's circle (20 wide).
        p.map(|(x, y)| {
            let (dx, dy) = (x - 136.0, y - 136.0);
            let r = dx.hypot(dy);
            let k = if r > 0.0 { (r - 20.0).max(0.0) / r } else { 0.0 };
            let (x, y) = (136.0 + dx * k, 136.0 + dy * k);
            view! { <line class=class x1="136" y1="136" x2=format!("{x:.1}") y2=format!("{y:.1}") /> }
        })
    };
    let numbers = move || {
        let on_minutes = minutes.get();
        let cur = hm(&value.get());
        let other = (!on_minutes).then(|| hm(&faint.get())).flatten();
        let spots: Vec<(u32, (f64, f64), bool)> = if on_minutes {
            (0..12)
                .map(|i| (i * 5, dial_spot(i, OUTER), false))
                .collect()
        } else {
            (12..24)
                .map(|h| (h, hour_spot(h), false))
                .chain((0..12).map(|h| (h, hour_spot(h), true)))
                .collect()
        };
        spots
            .into_iter()
            .map(|(n, (x, y), inner)| {
                let on = cur.is_some_and(|(h, m)| if on_minutes { m == n } else { h == n });
                let dim = !on && other.is_some_and(|(h, _)| h == n);
                let shown = if on_minutes {
                    format!(":{n:02}")
                } else {
                    format!("{n:02}")
                };
                let text = format!("{n:02}");
                view! {
                    <button type="button" class="dt-num"
                        class:dt-num-inner=inner class:dt-num-on=on class:dt-num-faint=dim
                        class:t-body=!inner class:t-caption=inner
                        style=format!("left:{x:.1}px;top:{y:.1}px")
                        aria-label=shown aria-pressed=if on { "true" } else { "false" }
                        on:click=move |_| {
                            let (h, m) = hm(&value.get_untracked()).unwrap_or((n.min(23), 0));
                            if on_minutes {
                                value.set(format!("{h:02}:{n:02}"));
                                on_minute.run(());
                            } else {
                                value.set(format!("{n:02}:{m:02}"));
                                minutes.set(true);
                            }
                        }>
                        {text}
                    </button>
                }
            })
            .collect_view()
    };
    let _ = ui;
    view! {
        <div class="dt-clock" role="group" aria-label=label dir="ltr">
            <svg class="dt-hands" viewBox="0 0 272 272" aria-hidden="true">
                <circle class="dt-face" cx="136" cy="136" r="136" />
                {move || line(faint_hand(), "dt-hand-faint")}
                {move || line(hand(), "dt-hand")}
                <circle class="dt-pivot" cx="136" cy="136" r="3" />
            </svg>
            {numbers}
        </div>
    }
}

/// P1.16 A: Date, Start and End; the date on the month's days, the times on the clock.
#[component]
pub fn DateTimeSheet(
    open: RwSignal<bool>,
    day: RwSignal<String>,
    starts: RwSignal<String>,
    ends: RwSignal<String>,
    /// The workshop's other session days, shown faint.
    #[prop(into)]
    marked: Signal<Vec<String>>,
    /// What it shows when it opens: "date", "start" or "end".
    focus: RwSignal<&'static str>,
    /// P1.18's closing time (796:586): a date and one time, in `starts`; `ends` is unused.
    #[prop(optional)]
    single: bool,
    /// Only a date (P7.08): picking it is all there is to do.
    #[prop(optional)]
    day_only: bool,
    /// Only the start and the end (P7.09): the day is chosen elsewhere.
    #[prop(optional)]
    times_only: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let single = single || day_only;
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let d = RwSignal::new(String::new());
    let s = RwSignal::new(String::new());
    let e = RwSignal::new(String::new());
    let minutes = RwSignal::new(false);
    let month = RwSignal::new(Day {
        year: 2026,
        month: 1,
        day: 1,
    });
    Effect::new(move |_| {
        if !open.get() {
            return;
        }
        d.set(day.get_untracked());
        s.set(starts.get_untracked());
        e.set(ends.get_untracked());
        minutes.set(false);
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
        if single {
            return false;
        }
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
    let title = Signal::derive(move || {
        let lang = ui.lang.get();
        match focus.get() {
            "start" if single => t(lang, "sc-time-title", None),
            "start" => t(lang, "dt-start-title", None),
            "end" => t(lang, "dt-end-title", None),
            _ => calendar_title(month.get(), lang),
        }
    });
    let nav =
        ViewFn::from(move || {
            (focus.get() == "date").then(|| view! {
            <span class="dt-nav">
                <IconButton icon=Icon::ChevronStart label=tr("dt-prev")
                    on_click=Callback::new(move |_| month.update(|m| *m = m.month_shift(-1))) />
                <IconButton icon=Icon::Chevron label=tr("dt-next")
                    on_click=Callback::new(move |_| month.update(|m| *m = m.month_shift(1))) />
            </span>
        })
        });
    let grid = move || {
        let lang = ui.lang.get();
        let m = month.get();
        let lead = (m.weekday() + 2) % 7;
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
                            move |_| {
                                d.set(iso.clone());
                                if day_only {
                                    day.set(iso.clone());
                                    open.set(false);
                                    return;
                                }
                                focus.set("start");
                                minutes.set(false);
                            }
                        }>
                        {n}
                    </button>
                }
            })
            .collect_view();
        view! { <div class="dt-grid">{heads}{blanks}{days}</div> }
    };
    let clock = move || {
        let which = focus.get();
        let (value, other, label) = match which {
            "start" => (s, e, "dt-start-title"),
            "end" => (e, s, "dt-end-title"),
            _ => return None,
        };
        let after = Callback::new(move |_| {
            if which == "start" && !single {
                focus.set("end");
                minutes.set(false);
            }
        });
        let faint = Signal::derive(move || if single { String::new() } else { other.get() });
        let label = if single { "sc-time-title" } else { label };
        let long = move || {
            if single {
                return None;
            }
            length(ui.lang.get(), &s.get(), &e.get())
                .map(|l| view! { <p class="dt-length t-label-regular">{l}</p> })
        };
        Some(view! {
            <Clock value=value faint=faint minutes=minutes label=tr(label) on_minute=after />
            {long}
        })
    };
    let day_shown = Signal::derive(move || {
        Day::parse(&d.get())
            .map(|x| x.short_with_weekday(ui.lang.get()))
            .unwrap_or_default()
    });
    let time_box = move |which: &'static str, label: &'static str, v: RwSignal<String>| {
        view! {
            <label class="dt-time" class:dt-time-on=move || focus.get() == which>
                <span class="t-caption dt-time-label">{tr(label)}</span>
                <input class="dt-time-input t-code-large" inputmode="numeric" autocomplete="off"
                    maxlength="5" prop:value=move || v.get()
                    on:focus=move |_| { focus.set(which); minutes.set(false) }
                    on:input=move |ev| v.set(event_target_value(&ev))
                    on:blur=move |_| if let Some(c) = clean_time(&v.get_untracked()) { v.set(c) } />
            </label>
        }
    };
    let done = Callback::new(move |_| {
        if single {
            day.set(d.get_untracked());
            starts.set(clean_time(&s.get_untracked()).unwrap_or_default());
            open.set(false);
            return;
        }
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
    if day_only {
        return view! {
            <Sheet open=open title=title form=true tall=true title_end=nav>
                <div class="dt">{grid}</div>
            </Sheet>
        }
        .into_any();
    }
    view! {
        <Sheet open=open title=title form=true tall=true title_end=nav
            actions=Box::new(move || view! {
                <Button label=tr("dt-done") disabled=wrong on_click=done />
            }.into_any())>
            <div class="dt">
                {error}
                {move || (focus.get() == "date").then(grid)}
                {clock}
                <div class="dt-times" class:dt-times-two=single || times_only>
                    {(!times_only).then(|| view! {
                        <button type="button" class="dt-time" class:dt-time-on=move || focus.get() == "date"
                            on:click=move |_| focus.set("date")>
                            <span class="t-caption dt-time-label">{tr("ws-date")}</span>
                            <span class="dt-time-input t-body">{day_shown}</span>
                        </button>
                    })}
                    {time_box("start", if single { "sc-time" } else { "ws-start" }, s)}
                    {(!single).then(|| time_box("end", "ws-end", e))}
                </div>
            </div>
        </Sheet>
    }
    .into_any()
}

/// The P1.15 pane: the list, the session editor, or a group's editor and its sessions.
#[component]
#[allow(clippy::too_many_arguments)]
pub fn Sessions(
    form: SessionsForm,
    phone: bool,
    can_edit: bool,
    /// Whether they write the sessions' text and files.
    can_content: bool,
    on_save: Callback<()>,
    on_save_session: Callback<()>,
    on_delete: Callback<()>,
    /// P1.17: saves the group being edited (its sessions included).
    on_save_group: Callback<()>,
    on_delete_group: Callback<()>,
    on_back: Callback<()>,
) -> impl IntoView {
    let shown = move || {
        if form.group.with(Option::is_some) {
            if form.g_session.with(Option::is_some) {
                "group-session"
            } else {
                "group"
            }
        } else if form.editing.with(Option::is_some) {
            "session"
        } else {
            "list"
        }
    };
    view! {
        {move || match shown() {
            "group-session" => view! {
                <GroupSessionEditor form=form phone=phone can_edit=can_edit on_save=on_save_group />
            }.into_any(),
            "group" => view! {
                <GroupEditor form=form phone=phone can_edit=can_edit on_save=on_save_group />
            }.into_any(),
            "session" => view! {
                <SessionEditor form=form phone=phone can_edit=can_edit can_content=can_content on_save=on_save_session />
            }.into_any(),
            _ => view! {
                <SessionList form=form phone=phone can_edit=can_edit on_save=on_save on_back=on_back />
            }.into_any(),
        }}
        <DeleteSessionSheet form=form on_delete=on_delete />
        <DeleteGroupSheet form=form on_delete=on_delete_group />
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

/// What a save said, as the editor's banner: an end before the start, a room taken, a failure.
fn edit_banner(lang: Lang, state: EditState, start: String) -> Option<AnyView> {
    let text = match state {
        EditState::EndBeforeStart => {
            let mut a = FluentArgs::new();
            a.set("start", start);
            t(lang, "ws-end-before", Some(&a))
        }
        EditState::Taken(room, day, c) => {
            let mut a = FluentArgs::new();
            a.set("room", room);
            a.set(
                "day",
                Day::parse(&day)
                    .map(|d| d.short_with_weekday(lang))
                    .unwrap_or_default(),
            );
            a.set("from", c.starts);
            a.set("to", c.ends);
            a.set(
                "by",
                match c.group {
                    Some(g) => format!("{}{}{g}", c.name, sep(lang)),
                    None => c.name,
                },
            );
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
}

/// "A103, 12 seats", "Lab B12, 12 seats, its own times".
pub fn group_line(lang: Lang, g: &WorkshopGroup) -> String {
    let mut parts = Vec::new();
    if let Some(r) = &g.room {
        parts.push(r.clone());
    }
    if let Some(n) = g.seats {
        let mut a = FluentArgs::new();
        a.set("n", n);
        parts.push(t(lang, "wg-seats-n", Some(&a)));
    }
    if !g.times.is_empty() {
        parts.push(t(lang, "wg-own-times-line", None));
    }
    parts.join(sep(lang))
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
    let add_group = Callback::new(move |_| form.open_group(ui.lang.get_untracked(), None));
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
    // P1.17: the groups under the sessions, or "Split into groups".
    let groups = move || {
        let lang = ui.lang.get();
        let list = form.groups.get();
        if list.is_empty() {
            return (can_edit && form.sessions.with(|v| !v.is_empty())).then(|| {
                view! {
                    <div class="ws-split">
                        <Button label=tr("wg-split") kind=ButtonKind::Secondary on_click=add_group />
                    </div>
                }
                .into_any()
            });
        }
        let mut a = FluentArgs::new();
        a.set("n", list.len());
        let head = t(lang, "wg-count", Some(&a));
        let items = list
            .iter()
            .enumerate()
            .map(|(i, g)| {
                view! {
                    <ListRow title=g.name.clone() caption=group_line(lang, g) end=RowEnd::Chevron
                        on_click=Callback::new(move |_| form.open_group(ui.lang.get_untracked(), Some(i))) />
                }
            })
            .collect_view();
        Some(
            view! {
                {if can_edit {
                    view! { <SectionHeader title=head action=tr("ws-add") on_action=add_group /> }.into_any()
                } else {
                    view! { <SectionHeader title=head /> }.into_any()
                }}
                <ListCard>{items}</ListCard>
            }
            .into_any(),
        )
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
            {groups}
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
    can_content: bool,
    on_save: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let which = form.editing.get_untracked().flatten();
    let number = which.map_or_else(|| form.sessions.with_untracked(Vec::len) + 1, |i| i + 1);
    let heading = Signal::derive(move || session_name(ui.lang.get(), number));
    let picker = form.picker;
    // Figma draws the sheet with End being set (756:203); opened from a box, that box.
    let focus = RwSignal::new(if picker.get_untracked() {
        "end"
    } else {
        "date"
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
    // Last day (829:515): its own calendar, the first day shown faint; picking the first
    // day again makes it one day.
    let last_picker = RwSignal::new(false);
    let last_focus = RwSignal::new("date");
    let (spare_start, spare_end) = (RwSignal::new(String::new()), RwSignal::new(String::new()));
    let last_shown = Signal::derive(move || {
        let first = Day::parse(&form.day.get());
        Day::parse(&form.ends_day.get())
            .filter(|d| first.is_some_and(|f| *d > f))
            .map(|d| d.short_with_weekday(ui.lang.get()))
            .unwrap_or_default()
    });
    let first_marked = Signal::derive(move || {
        let d = form.day.get();
        if d.is_empty() { Vec::new() } else { vec![d] }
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
    let banner = move || edit_banner(ui.lang.get(), form.edit_state.get(), form.starts.get());
    let content = form.content;
    let text_files = use_context::<SessionFiles>().map(|f| f.text);
    // Another session's trouble isn't this one's.
    if let Some(f) = text_files
        && f.failed.with_untracked(Option::is_some)
    {
        f.failed.set(None);
    }
    let on_the_way =
        Memo::new(move |_| content.is_sending() || text_files.is_some_and(|f| f.going.get() > 0));
    // Save was pressed while a file was on its way: it saves once the file is there.
    let waits = RwSignal::new(false);
    let save = Callback::new(move |_| {
        if form.edit_state.get_untracked() == EditState::Saving {
            return;
        }
        if on_the_way.get_untracked() {
            waits.set(true);
            return;
        }
        if !can_edit {
            on_save.run(());
            return;
        }
        // Over several days the end is on the last day, so it may be before the start.
        if form.last_day().is_none()
            && !ends_after(&form.starts.get_untracked(), &form.ends.get_untracked())
        {
            form.edit_state.set(EditState::EndBeforeStart);
            return;
        }
        on_save.run(());
    });
    Effect::new(move |_| {
        if waits.get() && !on_the_way.get() {
            waits.set(false);
            let lost = content.failed.with_untracked(Option::is_some)
                || text_files.is_some_and(|f| f.failed.with_untracked(Option::is_some));
            // One didn't get there: it says so, and saving waits for them.
            if !lost {
                save.run(());
            }
        }
    });
    let busy = Signal::derive(move || form.edit_state.get() == EditState::Saving || waits.get());
    let disabled = Signal::stored(!can_edit);
    let delete = move || {
        which.filter(|_| can_edit).map(|i| {
            view! {
                <Button label=tr("ws-delete") kind=ButtonKind::Destructive
                    on_click=Callback::new(move |_| form.deleting.set(Some(i))) />
            }
        })
    };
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
                    <PickBox label=tr("ws-date") shown=day_shown disabled=disabled on_click=open_picker("date") />
                    <PickBox label=tr("ws-start") shown=form.starts disabled=disabled on_click=open_picker("start") />
                    <PickBox label=tr("ws-end") shown=form.ends disabled=disabled on_click=open_picker("end") />
                    <PickBox label=tr("ws-last-day") shown=last_shown disabled=disabled
                        on_click=Callback::new(move |_| {
                            last_focus.set("date");
                            last_picker.set(true)
                        }) />
                </div>
                <RoomField label=tr("ws-room") value=form.room rooms=form.rooms disabled=disabled />
                <TextField label=tr("ws-prepare") value=form.prepare disabled=disabled autocomplete="off" />
            </form>
            <SessionContent form=content can_edit=can_content />
            // On a phone Save stays in its bar and the delete ends the page.
            {phone.then(|| view! { <div class="ws-split">{delete()}</div> })}
            {(can_edit || can_content).then(|| view! {
                <div class:wb-save=!phone class:ws-actions=!phone class:wb-bar=phone>
                    <Button label=tr("wb-save") busy=busy on_click=save />
                    {(!phone).then(delete)}
                </div>
            })}
            <DateTimeSheet open=picker day=form.day starts=form.starts ends=form.ends
                marked=marked focus=focus />
            <DateTimeSheet open=last_picker day=form.ends_day starts=spare_start ends=spare_end
                marked=first_marked focus=last_focus />
        </div>
    }
}

/// P1.17 group editor (758:868): name, room, seats, and its times: the sessions' or its own.
#[component]
fn GroupEditor(
    form: SessionsForm,
    phone: bool,
    can_edit: bool,
    on_save: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let which = form.group.get_untracked().flatten();
    let heading = Signal::derive(move || {
        let n = form.g_name.get();
        if n.trim().is_empty() {
            t(ui.lang.get(), "wg-group", None)
        } else {
            n
        }
    });
    let kinds = Signal::derive(move || {
        let lang = ui.lang.get();
        vec![
            ChoiceOption {
                value: "same".into(),
                label: t(lang, "wg-same-times", None),
            },
            ChoiceOption {
                value: "own".into(),
                label: t(lang, "wg-own-times", None),
            },
        ]
    });
    Effect::new(move |was: Option<(String, String, String)>| {
        let now = (
            form.g_room.get(),
            form.g_times_kind.get(),
            form.g_name.get(),
        );
        if was.is_some_and(|w| w != now)
            && matches!(form.g_state.get_untracked(), EditState::Taken(..))
        {
            form.g_state.set(EditState::Idle);
        }
        now
    });
    let banner = move || edit_banner(ui.lang.get(), form.g_state.get(), String::new());
    let own_rows = move || {
        if form.g_times_kind.get() != "own" {
            return None;
        }
        let lang = ui.lang.get();
        let g = WorkshopGroup {
            times: form.g_times.get(),
            room: Some(form.g_room.get()).filter(|r| !r.trim().is_empty()),
            ..WorkshopGroup::default()
        };
        let rows = form
            .sessions
            .get()
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let slot = form.slot(&g, s);
                let mut a = FluentArgs::new();
                a.set("n", i + 1);
                a.set(
                    "title",
                    s.title.clone().unwrap_or_else(|| session_name(lang, i + 1)),
                );
                // Its times; a room only when this session has its own.
                let own_room = g.time(&s.id).and_then(|t| t.room.clone());
                let line = session_line(
                    lang,
                    &WorkshopSession {
                        room: own_room,
                        ..slot
                    },
                    "",
                );
                view! {
                    <ListRow title=t(lang, "ws-row", Some(&a)) caption=line end=RowEnd::Chevron
                        on_click=Callback::new(move |_| form.open_group_session(i)) />
                }
            })
            .collect_view();
        Some(view! { <ListCard>{rows}</ListCard> })
    };
    let save = Callback::new(move |_| {
        if form.g_state.get_untracked() != EditState::Saving {
            on_save.run(());
        }
    });
    let busy = Signal::derive(move || form.g_state.get() == EditState::Saving);
    let disabled = Signal::stored(!can_edit);
    view! {
        <div class="wb ws" class:wb-phone=phone>
            <nav class="auth-nav give-nav">
                <IconButton icon=Icon::Back label=tr("go-back")
                    on_click=Callback::new(move |_| form.group.set(None)) />
            </nav>
            <h2 class="t-large-title wb-title">{heading}</h2>
            {banner}
            <form class="wb-form" on:submit=move |ev| { ev.prevent_default(); save.run(()) }>
                <TextField label=tr("wg-name") value=form.g_name disabled=disabled autocomplete="off" />
                <RoomField label=tr("ws-room") value=form.g_room rooms=form.rooms disabled=disabled />
                <TextField label=tr("wg-seats") value=form.g_seats disabled=disabled
                    inputmode="numeric" autocomplete="off" />
            </form>
            <ChoiceGroup label=tr("wg-times") options=kinds value=form.g_times_kind />
            {own_rows}
            {can_edit.then(|| view! {
                <div class:wb-save=!phone class:ws-actions=!phone class:wb-bar=phone>
                    <Button label=tr("wb-save") busy=busy on_click=save />
                    {which.map(|_| view! {
                        <Button label=tr("wg-delete") kind=ButtonKind::Destructive
                            on_click=Callback::new(move |_| form.g_deleting.set(true)) />
                    })}
                </div>
            })}
        </div>
    }
}

/// P1.17 a group's session (792:461): its own day, time and room, or the session's.
#[component]
fn GroupSessionEditor(
    form: SessionsForm,
    phone: bool,
    can_edit: bool,
    on_save: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let i = form.g_session.get_untracked().unwrap_or(0);
    let heading = Signal::derive(move || {
        let mut a = FluentArgs::new();
        a.set("group", form.g_name.get());
        a.set("n", i + 1);
        t(ui.lang.get(), "wg-session-title", Some(&a))
    });
    let caption = Signal::derive(move || {
        let lang = ui.lang.get();
        let s = form
            .sessions
            .with(|v| v.get(i).cloned())
            .unwrap_or_default();
        let mut a = FluentArgs::new();
        a.set("line", session_line(lang, &s, &form.default_room.get()));
        t(lang, "wg-the-session", Some(&a))
    });
    let picker = form.gs_picker;
    let focus = RwSignal::new("date");
    let open_picker = move |f: &'static str| {
        Callback::new(move |_| {
            focus.set(f);
            picker.set(true)
        })
    };
    let day_shown = Signal::derive(move || {
        Day::parse(&form.gs_day.get())
            .map(|d| d.short_with_weekday(ui.lang.get()))
            .unwrap_or_default()
    });
    let marked = Signal::derive(move || {
        form.sessions
            .with(|v| v.iter().filter_map(|s| s.day.clone()).collect::<Vec<_>>())
    });
    let banner = move || edit_banner(ui.lang.get(), form.g_state.get(), form.gs_starts.get());
    let save = move |back: bool| {
        Callback::new(move |_| {
            if form.g_state.get_untracked() == EditState::Saving {
                return;
            }
            if !back
                && !ends_after(
                    &form.gs_starts.get_untracked(),
                    &form.gs_ends.get_untracked(),
                )
            {
                form.g_state.set(EditState::EndBeforeStart);
                return;
            }
            form.g_times.set(form.with_group_session(back));
            form.g_times_kind.set("own".into());
            on_save.run(());
        })
    };
    let busy = Signal::derive(move || form.g_state.get() == EditState::Saving);
    let disabled = Signal::stored(!can_edit);
    view! {
        <div class="wb ws" class:wb-phone=phone>
            <nav class="auth-nav give-nav">
                <IconButton icon=Icon::Back label=tr("go-back")
                    on_click=Callback::new(move |_| form.g_session.set(None)) />
            </nav>
            <h2 class="t-large-title wb-title">{heading}</h2>
            <p class="ws-caption t-body">{caption}</p>
            {banner}
            <form class="wb-form" on:submit=move |ev| { ev.prevent_default(); save(false).run(()) }>
                <div class="ws-when">
                    <PickBox label=tr("ws-date") shown=day_shown on_click=open_picker("date") />
                    <PickBox label=tr("ws-start") shown=form.gs_starts on_click=open_picker("start") />
                    <PickBox label=tr("ws-end") shown=form.gs_ends on_click=open_picker("end") />
                </div>
                <RoomField label=tr("ws-room") value=form.gs_room rooms=form.rooms disabled=disabled />
            </form>
            {can_edit.then(|| view! {
                <div class:wb-save=!phone class:ws-actions=!phone class:wb-bar=phone>
                    <Button label=tr("wb-save") busy=busy on_click=save(false) />
                    <Button label=tr("wg-back-to-session") kind=ButtonKind::Quiet on_click=save(true) />
                </div>
            })}
            <DateTimeSheet open=picker day=form.gs_day starts=form.gs_starts ends=form.gs_ends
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
    // Nobody is told of a session that already took place.
    let body = Signal::derive(move || {
        let lang = ui.lang.get();
        let told = form.told.get();
        let over = form.deleting.get().is_some_and(|i| {
            form.sessions.with(|v| {
                let day = v.get(i).and_then(|s| s.ends_day.clone().or(s.day.clone()));
                day.is_some_and(|d| d < today())
            })
        });
        let note = (told > 0 && !over).then(|| {
            let mut a = FluentArgs::new();
            a.set("n", told);
            t(lang, "ws-delete-told", Some(&a))
        });
        [note.unwrap_or_default(), t(lang, "ws-delete-body", None)].sentences()
    });
    let busy = Signal::derive(move || form.state.get() == ListState::Saving);
    view! {
        <Sheet open=open title=title body=body form=true confirm_dialog=true actions_start=true
            actions=Box::new(move || view! {
                <Button label=tr("ws-keep") kind=ButtonKind::Quiet on_click=Callback::new(move |_| open.set(false)) />
                <Button label=tr("ws-delete") kind=ButtonKind::Destructive busy=busy on_click=on_delete />
            }.into_any()) />
    }
}

/// "Delete group B?": the group goes and the groups are saved.
#[component]
fn DeleteGroupSheet(form: SessionsForm, on_delete: Callback<()>) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let open = RwSignal::new(false);
    Effect::new(move |_| {
        let want = form.g_deleting.get();
        if open.get_untracked() != want {
            open.set(want);
        }
    });
    Effect::new(move |_| {
        if !open.get() && form.g_deleting.get_untracked() {
            form.g_deleting.set(false);
        }
    });
    let title = Signal::derive(move || {
        let mut a = FluentArgs::new();
        a.set("name", form.g_name.get());
        t(ui.lang.get(), "wg-delete-title", Some(&a))
    });
    let body = Signal::derive(move || {
        let lang = ui.lang.get();
        let group = form.group.get().flatten();
        let group = group.and_then(|i| form.groups.with(|v| v.get(i).cloned()));
        let Some(g) = group.filter(|g| g.people > 0) else {
            return t(lang, "wg-delete-body", None);
        };
        let told = form.told.get() > 0;
        let (moves, note) = match g.goes_to {
            Some(to) => {
                let mut a = FluentArgs::new();
                a.set("n", g.people);
                a.set("group", to);
                (t(lang, "wg-delete-moves", Some(&a)), "wg-delete-note")
            }
            None => (t(lang, "wg-delete-alone", None), "wg-delete-note-alone"),
        };
        let note = if told {
            t(lang, note, None)
        } else {
            String::new()
        };
        [moves, note].sentences()
    });
    let busy = Signal::derive(move || form.g_state.get() == EditState::Saving);
    view! {
        <Sheet open=open title=title body=body form=true confirm_dialog=true actions_start=true
            actions=Box::new(move || view! {
                <Button label=tr("ws-keep") kind=ButtonKind::Quiet on_click=Callback::new(move |_| open.set(false)) />
                <Button label=tr("wg-delete") kind=ButtonKind::Destructive busy=busy on_click=on_delete />
            }.into_any()) />
    }
}

/// `#ws-{full,empty,delete,saving,notsaved,groups,group,groupown,groupdelete,groupdeletelast,grouptaken,
/// groupsession}`, `#wse-{full,taken,endbefore,saving,room}` and `#wdt-{full,endbefore}`:
/// Figma's Embedded Systems.
#[cfg(debug_assertions)]
pub fn sample(form: &SessionsForm, state: &str) {
    let s =
        |title: &str, day: &str, starts: &str, ends: &str, room: Option<&str>| WorkshopSession {
            id: day.into(),
            title: Some(title.into()),
            day: Some(day.into()),
            ends_day: None,
            starts: Some(starts.into()),
            ends: Some(ends.into()),
            room: room.map(str::to_string),
            prepare: None,
            body: None,
            files: None,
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
    form.rooms.set(vec![
        "A103".into(),
        "B204".into(),
        "Lab B12".into(),
        "Lab C04".into(),
    ]);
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
    form.told.set(23);
    if state.starts_with("group") {
        let own = |session: &str, day: &str| GroupTime {
            session: session.into(),
            day: Some(day.into()),
            starts: Some("16:00".into()),
            ends: Some(
                if session == "2026-12-13" {
                    "19:00"
                } else {
                    "18:00"
                }
                .into(),
            ),
            room: None,
        };
        form.groups.set(vec![
            WorkshopGroup {
                id: "a".into(),
                name: "Group A".into(),
                seats: Some(12),
                room: Some("A103".into()),
                times: Vec::new(),
                people: 12,
                goes_to: (state != "groupdeletelast").then(|| "Group B".into()),
            },
            WorkshopGroup {
                id: "b".into(),
                name: "Group B".into(),
                seats: Some(12),
                room: Some("Lab B12".into()),
                times: vec![
                    own("2026-12-08", "2026-12-10"),
                    own("2026-12-10", "2026-12-13"),
                    own("2026-12-13", "2026-12-15"),
                ],
                people: 12,
                goes_to: Some("Group A".into()),
            },
        ]);
    }
    match state {
        "delete" => form.deleting.set(Some(2)),
        "saving" => form.state.set(ListState::Saving),
        "notsaved" => form.state.set(ListState::Failed(ErrorCode::D500)),
        "group" | "groupdelete" | "groupdeletelast" | "grouptaken" => {
            form.open_group(Lang::En, Some(0));
            if state.starts_with("groupdelete") {
                form.g_deleting.set(true);
            }
            if state == "grouptaken" {
                form.g_state.set(EditState::Taken(
                    "A103".into(),
                    "2026-12-08".into(),
                    RoomClash {
                        name: "Robotics team meeting".into(),
                        group: None,
                        starts: "14:00".into(),
                        ends: "16:00".into(),
                    },
                ));
            }
        }
        "groupown" => form.open_group(Lang::En, Some(1)),
        "groupsession" => {
            form.open_group(Lang::En, Some(1));
            form.open_group_session(1);
        }
        _ => {}
    }
}

#[cfg(debug_assertions)]
pub fn sample_editor(form: &SessionsForm, state: &str) {
    sample(form, "full");
    form.open(Some(2));
    crate::screens::session_files::sample(&form.content, state);
    match state {
        "taken" => form.edit_state.set(EditState::Taken(
            "A103".into(),
            "2026-12-13".into(),
            RoomClash {
                name: "Robotics team meeting".into(),
                group: None,
                starts: "14:00".into(),
                ends: "16:00".into(),
            },
        )),
        "endbefore" => form.edit_state.set(EditState::EndBeforeStart),
        // 759:4689: "Lab" typed, the rooms that match offered.
        "room" => {
            let room = form.room;
            set_timeout(
                move || room.set("Lab".into()),
                std::time::Duration::from_millis(100),
            );
        }
        // P1.16: the sheet open on the third session's end; its end before its start.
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

    #[test]
    fn lengths_read_as_hours() {
        // Fluent wraps each value in isolation marks.
        let plain = |a: &str, b: &str| {
            length(Lang::En, a, b).map(|s| s.replace(['\u{2068}', '\u{2069}'], ""))
        };
        assert_eq!(plain("14:00", "17:00").as_deref(), Some("3 hours"));
        assert_eq!(
            plain("14:00", "15:30").as_deref(),
            Some("1 hour 30 minutes")
        );
        assert_eq!(plain("14:00", "14:45").as_deref(), Some("45 minutes"));
        assert_eq!(plain("14:00", "13:00"), None);
    }

    #[test]
    fn hours_sit_on_two_rings() {
        let (x, y) = hour_spot(12);
        assert!((x - 136.0).abs() < 0.01 && (y - 28.0).abs() < 0.01);
        let (_, y0) = hour_spot(0);
        assert!((y0 - 66.0).abs() < 0.01);
    }
}
