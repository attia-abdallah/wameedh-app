//! P1.18 Seats and closing (Figma 453:27772, phone 58:3954): the seat count, shown
//! publicly or not (private by default, vision 7.4), and the one way applications close
//! (vision 7.5). Choosing "On a date" or "A set time before session 1" opens its sheet
//! (796:586, 796:739); the chosen row opens it again. A new draft starts on "When an
//! organiser closes them", the way that needs nothing more.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::date::Day;
use wameedh_core::{ErrorCode, Lang};
use wameedh_supa::workshops::Editor;

use crate::app::Ui;
use crate::controls::{Button, IconButton, SectionHeader, Sheet, Switch, TextField};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::sessions::DateTimeSheet;

/// The five ways, in Figma's order.
pub const CLOSES: [&str; 5] = ["date", "seats", "before_first", "by_hand", "last"];
const HOURS_MAX: u32 = 720;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeatsState {
    Idle,
    Saving,
    /// 0 or nothing: "At least 1 seat".
    NoSeats,
    Failed(ErrorCode),
}

#[derive(Clone, Copy)]
pub struct SeatsForm {
    pub seats: RwSignal<String>,
    pub public: RwSignal<bool>,
    pub closes: RwSignal<String>,
    /// The closing day (ISO) and time, Algeria's time.
    pub day: RwSignal<String>,
    pub time: RwSignal<String>,
    pub hours: RwSignal<String>,
    /// People already accepted, once applications exist (P1.25). Seats are a
    /// recommendation (abdallah, 16 Dec): more accepted than seats is a note, never a stop.
    pub accepted: RwSignal<Option<u32>>,
    pub state: RwSignal<SeatsState>,
    pub picker: RwSignal<bool>,
    pub hours_open: RwSignal<bool>,
}

impl Default for SeatsForm {
    fn default() -> Self {
        Self::new()
    }
}

impl SeatsForm {
    pub fn new() -> Self {
        Self {
            seats: RwSignal::new(String::new()),
            public: RwSignal::new(false),
            closes: RwSignal::new("by_hand".into()),
            day: RwSignal::new(String::new()),
            time: RwSignal::new(String::new()),
            hours: RwSignal::new(String::new()),
            accepted: RwSignal::new(None),
            state: RwSignal::new(SeatsState::Idle),
            picker: RwSignal::new(false),
            hours_open: RwSignal::new(false),
        }
    }

    pub fn fill(&self, e: &Editor) {
        self.seats
            .set(e.seats.map(|n| n.to_string()).unwrap_or_default());
        self.public.set(e.seats_public);
        let closes = e
            .closes
            .clone()
            .filter(|c| CLOSES.contains(&c.as_str()))
            .unwrap_or_else(|| "by_hand".into());
        self.closes.set(closes);
        let at = e.closes_at.clone().unwrap_or_default();
        let (day, time) = at.split_once('T').unwrap_or(("", ""));
        self.day.set(day.to_string());
        self.time.set(time.chars().take(5).collect());
        self.hours
            .set(e.closes_hours.map(|n| n.to_string()).unwrap_or_default());
        self.state.set(SeatsState::Idle);
    }

    /// The seat count typed, when it is a whole number.
    pub fn seat_count(&self) -> Option<u32> {
        self.seats.with_untracked(|s| s.trim().parse().ok())
    }

    pub fn hour_count(&self) -> Option<u32> {
        self.hours
            .with_untracked(|s| s.trim().parse().ok())
            .filter(|h| (1..=HOURS_MAX).contains(h))
    }

    /// "2026-12-07T23:59", when the date way has both.
    pub fn closes_at(&self) -> Option<String> {
        let (d, t) = (self.day.get_untracked(), self.time.get_untracked());
        (!d.is_empty() && t.len() == 5).then(|| format!("{d}T{t}"))
    }

    /// What stops a save, checked before it is sent: no seats.
    pub fn check(&self) -> Option<SeatsState> {
        match self.seat_count() {
            None | Some(0) => Some(SeatsState::NoSeats),
            Some(_) => None,
        }
    }

    /// More people accepted than the seats typed: how many (140:12841, a note).
    pub fn over(&self) -> Option<u32> {
        let n: u32 = self.seats.with(|s| s.trim().parse().ok())?;
        self.accepted.get().filter(|&a| a > n)
    }
}

/// "Mon 7 Dec at 23:59".
fn date_line(lang: Lang, day: &str, time: &str) -> Option<String> {
    let d = Day::parse(day)?;
    let mut a = FluentArgs::new();
    a.set("day", d.short_with_weekday(lang));
    a.set("time", time.to_string());
    Some(t(lang, "sc-at", Some(&a)))
}

#[component]
pub fn Seats(
    form: SeatsForm,
    phone: bool,
    can_edit: bool,
    on_save: Callback<()>,
    on_back: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    // Typing clears a seats error.
    Effect::new(move |was: Option<String>| {
        let now = form.seats.get();
        if was.is_some_and(|w| w != now) && form.state.get_untracked() == SeatsState::NoSeats {
            form.state.set(SeatsState::Idle);
        }
        now
    });
    let seats_error = Signal::derive(move || {
        let lang = ui.lang.get();
        match form.state.get() {
            SeatsState::NoSeats => Some(t(lang, "sc-no-seats", None)),
            _ => None,
        }
    });
    let seats_note = Signal::derive(move || {
        form.over()
            .map(|n| {
                let mut a = FluentArgs::new();
                a.set("n", n);
                t(ui.lang.get(), "sc-fewer", Some(&a))
            })
            .unwrap_or_default()
    });
    let banner = move || match form.state.get() {
        SeatsState::Failed(code) => {
            let mut a = FluentArgs::new();
            a.set("code", code.as_str());
            Some(view! {
                <p class="form-message form-message-error t-label-regular" role="alert">
                    <IconView icon=Icon::Alert size=18 /><span>{t(ui.lang.get(), "wb-failed", Some(&a))}</span>
                </p>
            })
        }
        _ => None,
    };
    // The date sheet's own signals: Start holds the closing time; End is unused.
    let focus = RwSignal::new("date");
    let unused = RwSignal::new(String::new());
    let choose = move |way: &'static str| {
        if !can_edit {
            return;
        }
        let again = form.closes.get_untracked() == way;
        form.closes.set(way.into());
        match way {
            "date" if again || form.closes_at().is_none() => {
                focus.set(if form.day.get_untracked().is_empty() {
                    "date"
                } else {
                    "start"
                });
                form.picker.set(true);
            }
            "before_first" if again || form.hour_count().is_none() => form.hours_open.set(true),
            _ => {}
        }
    };
    let options = move || {
        let lang = ui.lang.get();
        let chosen = form.closes.get();
        CLOSES
            .iter()
            .map(|&way| {
                let caption = match way {
                    "date" => date_line(lang, &form.day.get(), &form.time.get()),
                    "before_first" => form.hours.with(|h| h.trim().parse::<u32>().ok()).map(|h| {
                        let mut a = FluentArgs::new();
                        a.set("h", h);
                        t(lang, "dt-hours", Some(&a))
                    }),
                    _ => None,
                };
                let on = chosen == way;
                view! {
                    <button type="button" role="radio" class="sc-option"
                        aria-checked=if on { "true" } else { "false" } disabled=!can_edit
                        on:click=move |_| choose(way)>
                        <span class="sc-dot" class:sc-dot-on=on aria-hidden="true"></span>
                        <span class="sc-option-text">
                            <span class="t-body">{t(lang, &format!("sc-way-{way}"), None)}</span>
                            {caption.map(|c| view! { <span class="t-caption sc-caption">{c}</span> })}
                        </span>
                    </button>
                }
            })
            .collect_view()
    };
    let save = Callback::new(move |_| {
        if form.state.get_untracked() == SeatsState::Saving {
            return;
        }
        if let Some(stop) = form.check() {
            form.state.set(stop);
            return;
        }
        match form.closes.get_untracked().as_str() {
            "date" if form.closes_at().is_none() => {
                focus.set("date");
                form.picker.set(true);
            }
            "before_first" if form.hour_count().is_none() => form.hours_open.set(true),
            _ => on_save.run(()),
        }
    });
    let busy = Signal::derive(move || form.state.get() == SeatsState::Saving);
    let disabled = Signal::stored(!can_edit);
    let marked = Signal::stored(Vec::<String>::new());
    view! {
        <div class="wb sc" class:wb-phone=phone>
            {phone.then(|| view! {
                <nav class="auth-nav give-nav">
                    <IconButton icon=Icon::Back label=tr("go-back") on_click=on_back />
                </nav>
            })}
            <h2 class="t-large-title wb-title">{tr("we-part-seats")}</h2>
            {banner}
            <form class="wb-form" on:submit=move |ev| { ev.prevent_default(); save.run(()) }>
                <TextField label=tr("sc-seats") value=form.seats helper=seats_note error=seats_error disabled=disabled
                    inputmode="numeric" autocomplete="off" />
                <div class="qe-rule">
                    <span class="qe-rule-text">
                        <span class="t-body qe-rule-label">{tr("sc-public")}</span>
                        <span class="t-caption qe-rule-caption">{tr("sc-public-off")}</span>
                    </span>
                    <Switch on=form.public label=tr("sc-public") disabled=disabled />
                </div>
            </form>
            <div class="sc-close">
                <SectionHeader title=tr("sc-close") />
                <div class="sc-options" role="radiogroup" aria-label=tr("sc-close")>{options}</div>
            </div>
            {can_edit.then(|| view! {
                <div class:wb-save=!phone class:wb-bar=phone>
                    <Button label=tr("wb-save") busy=busy on_click=save />
                </div>
            })}
            <DateTimeSheet open=form.picker day=form.day starts=form.time ends=unused marked=marked
                focus=focus single=true />
            <HoursSheet form=form />
        </div>
    }
}

/// 796:739: the hours before session 1.
#[component]
fn HoursSheet(form: SeatsForm) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let typed = RwSignal::new(String::new());
    let wrong = RwSignal::new(false);
    Effect::new(move |_| {
        if form.hours_open.get() {
            typed.set(form.hours.get_untracked());
            wrong.set(false);
        }
    });
    let error = Signal::derive(move || {
        wrong.get().then(|| {
            let mut a = FluentArgs::new();
            a.set("max", HOURS_MAX);
            t(ui.lang.get(), "sc-hours-range", Some(&a))
        })
    });
    let done = Callback::new(move |_| {
        let ok = typed
            .with_untracked(|s| s.trim().parse::<u32>().ok())
            .filter(|h| (1..=HOURS_MAX).contains(h));
        match ok {
            Some(h) => {
                form.hours.set(h.to_string());
                form.hours_open.set(false);
            }
            None => wrong.set(true),
        }
    });
    view! {
        <Sheet open=form.hours_open title=tr("sc-hours-title") form=true
            actions=Box::new(move || view! { <Button label=tr("dt-done") on_click=done /> }.into_any())>
            <form class="sc-hours" on:submit=move |ev| { ev.prevent_default(); done.run(()) }>
                <TextField label=tr("sc-hours") value=typed error=error inputmode="numeric" autocomplete="off" />
            </form>
        </Sheet>
    }
}

/// `#wsc-{full,noseats,more,saving,notsaved,date,hours}`: Figma's Embedded Systems.
#[cfg(debug_assertions)]
pub fn sample(form: &SeatsForm, state: &str) {
    form.seats.set("24".into());
    form.closes.set("date".into());
    form.day.set("2026-12-07".into());
    form.time.set("23:59".into());
    form.hours.set("48".into());
    match state {
        "noseats" => {
            form.seats.set("0".into());
            form.state.set(SeatsState::NoSeats);
        }
        "more" => {
            form.seats.set("20".into());
            form.accepted.set(Some(23));
        }
        "saving" => form.state.set(SeatsState::Saving),
        "notsaved" => form.state.set(SeatsState::Failed(ErrorCode::D500)),
        "date" => form.picker.set(true),
        "hours" => {
            form.closes.set("before_first".into());
            form.hours_open.set(true);
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_closing_date_needs_both_halves() {
        let owner = Owner::new();
        owner.with(|| {
            let f = SeatsForm::new();
            assert_eq!(f.closes_at(), None);
            f.day.set("2026-12-07".into());
            assert_eq!(f.closes_at(), None);
            f.time.set("23:59".into());
            assert_eq!(f.closes_at().as_deref(), Some("2026-12-07T23:59"));
        });
    }

    #[test]
    fn seats_stop_only_under_one() {
        let owner = Owner::new();
        owner.with(|| {
            let f = SeatsForm::new();
            f.seats.set("0".into());
            assert_eq!(f.check(), Some(SeatsState::NoSeats));
            f.seats.set("20".into());
            f.accepted.set(Some(23));
            assert_eq!(f.check(), None);
            assert_eq!(f.over(), Some(23));
            f.seats.set("23".into());
            assert_eq!(f.over(), None);
        });
    }
}
