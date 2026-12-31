//! The calendar every date is picked on (P1.16, Figma 453:20620, and 1439:105293 of 31 Dec):
//! the month's days, the week from Saturday. Its title is two words to press: the month
//! shows the twelve months, the year shows the years, and pressing the same word again goes
//! back to the days. The arrows go month by month, year by year over the months, and are
//! gone over the years, which scroll.

use leptos::html;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::{Day, days_in_month, month_name, week_heads};

use super::text_field::next_id;
use super::{Button, ButtonKind, IconButton, Sheet};
use crate::app::Ui;
use crate::i18n::t;
use crate::icons::{Icon, IconView};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shows {
    Days,
    Months,
    Years,
}

/// Today, as the device says it.
fn device_today() -> Day {
    let now = js_sys::Date::new_0();
    Day {
        year: now.get_full_year() as i32,
        month: now.get_month() as u8 + 1,
        day: now.get_date() as u8,
    }
}

/// The month kept inside the first and the last that can be picked.
fn kept_within(month: Day, first: Option<Day>, last: Option<Day>) -> Day {
    let month = month.month_shift(0);
    match (first, last) {
        (Some(f), _) if month < f.month_shift(0) => f.month_shift(0),
        (_, Some(l)) if month > l.month_shift(0) => l.month_shift(0),
        _ => month,
    }
}

/// The years offered: those that can be picked, or a lifetime back and twenty years on.
fn years(shown: i32, now: i32, first: Option<Day>, last: Option<Day>) -> Vec<i32> {
    let from = first.map_or((now - 100).min(shown), |d| d.year);
    let to = last.map_or((now + 20).max(shown), |d| d.year);
    (from..=to).collect()
}

/// What an open calendar shows. The sheet around it says when it opens.
#[derive(Clone, Copy)]
pub struct Calendar {
    /// The first day of the month shown.
    month: RwSignal<Day>,
    shows: RwSignal<Shows>,
    /// The first day and the last that can be picked, "" for no such day.
    within: Signal<(String, String)>,
    month_word: NodeRef<html::Button>,
    year_word: NodeRef<html::Button>,
}

impl Calendar {
    pub fn new(within: Signal<(String, String)>) -> Self {
        Self {
            month: RwSignal::new(device_today().month_shift(0)),
            shows: RwSignal::new(Shows::Days),
            within,
            month_word: NodeRef::new(),
            year_word: NodeRef::new(),
        }
    }

    /// It opens on this day's month, or on today's.
    pub fn open_at(&self, day: &str) {
        let (first, last) = self.edges_untracked();
        let at = Day::parse(day).unwrap_or_else(device_today);
        self.month.set(kept_within(at, first, last));
        self.shows.set(Shows::Days);
    }

    /// Back on the days, when what is around it comes back to the date.
    pub fn show_days(&self) {
        self.shows.set(Shows::Days);
    }

    fn edges(&self) -> (Option<Day>, Option<Day>) {
        self.within.with(|(a, b)| (Day::parse(a), Day::parse(b)))
    }

    fn edges_untracked(&self) -> (Option<Day>, Option<Day>) {
        self.within
            .with_untracked(|(a, b)| (Day::parse(a), Day::parse(b)))
    }

    fn go(&self, by: i32) {
        let (first, last) = self.edges_untracked();
        self.month
            .update(|m| *m = kept_within(m.month_shift(by), first, last));
    }

    /// A month or a year was picked: the days again, and the keyboard on the word pressed.
    fn picked(&self, month: Day, word: NodeRef<html::Button>) {
        let (first, last) = self.edges_untracked();
        self.month.set(kept_within(month, first, last));
        self.shows.set(Shows::Days);
        if let Some(b) = word.get_untracked() {
            let _ = b.focus();
        }
    }

    /// "December", "2026": the sheet's title while the calendar shows.
    pub fn title(self) -> impl IntoView {
        let lang = expect_context::<Ui>().lang;
        let word = move |of: Shows, at: NodeRef<html::Button>, said: Signal<String>| {
            let on = move || self.shows.get() == of;
            view! {
                <button type="button" class="dt-word" node_ref=at
                    aria-expanded=move || on().to_string()
                    on:click=move |_| self.shows.update(|s| *s = if *s == of { Shows::Days } else { of })>
                    <span>{said}</span>
                    <IconView icon=Icon::ChevronDown size=16 />
                </button>
            }
        };
        view! {
            <span class="dt-words">
                {word(Shows::Months, self.month_word, Signal::derive(move || month_name(self.month.get().month, lang.get())))}
                {word(Shows::Years, self.year_word, Signal::derive(move || self.month.get().year.to_string()))}
            </span>
        }
    }

    /// The arrows at the end of the title.
    pub fn arrows(self) -> impl IntoView {
        let lang = expect_context::<Ui>().lang;
        let by_year = move || self.shows.get() == Shows::Months;
        let says = move |month: &'static str, year: &'static str| {
            Signal::derive(move || t(lang.get(), if by_year() { year } else { month }, None))
        };
        // What is left on that side, by months or by years.
        let ends = move |edge: Option<Day>| {
            edge.map(|e| {
                let m = self.month.get();
                if by_year() {
                    e.year.cmp(&m.year)
                } else {
                    e.month_shift(0).cmp(&m)
                }
            })
        };
        let first = Signal::derive(move || ends(self.edges().0).is_some_and(|o| o.is_ge()));
        let last = Signal::derive(move || ends(self.edges().1).is_some_and(|o| o.is_le()));
        let step = move |by: i32| {
            Callback::new(move |_| {
                let year = self.shows.get_untracked() == Shows::Months;
                self.go(if year { by * 12 } else { by });
            })
        };
        view! {
            <Show when=move || self.shows.get() != Shows::Years>
                <span class="dt-nav">
                    <IconButton icon=Icon::ChevronStart label=says("dt-prev", "dt-prev-year") disabled=first on_click=step(-1) />
                    <IconButton icon=Icon::Chevron label=says("dt-next", "dt-next-year") disabled=last on_click=step(1) />
                </span>
            </Show>
        }
    }

    /// The days (the marked ones faint), the months or the years.
    pub fn body(
        self,
        day: Signal<String>,
        marked: Signal<Vec<String>>,
        on_pick: Callback<String>,
    ) -> impl IntoView {
        let lang = expect_context::<Ui>().lang;
        move || match self.shows.get() {
            Shows::Days => self.days(lang.get(), day, marked, on_pick).into_any(),
            Shows::Months => self.months(lang.get()).into_any(),
            Shows::Years => self.years().into_any(),
        }
    }

    fn days(
        self,
        lang: Lang,
        day: Signal<String>,
        marked: Signal<Vec<String>>,
        on_pick: Callback<String>,
    ) -> impl IntoView {
        move || {
            let m = self.month.get();
            let (from, to) = self.within.get();
            let lead = (m.weekday() + 2) % 7;
            let one = |n: u8| {
                let iso = Day { day: n, ..m }.iso();
                let on = {
                    let iso = iso.clone();
                    Memo::new(move |_| day.with(|d| *d == iso))
                };
                let faint = marked.with(|v| v.contains(&iso));
                let off = iso < from || (!to.is_empty() && iso > to);
                view! {
                    <button type="button" class="dt-day t-body" class:dt-day-on=on class:dt-day-faint=faint
                        disabled=off aria-pressed=move || on.get().to_string()
                        on:click=move |_| on_pick.run(iso.clone())>{n}</button>
                }
            };
            view! {
                <div class="dt-grid">
                    {week_heads(lang).iter().map(|h| view! { <span class="dt-head t-caption">{*h}</span> }).collect_view()}
                    {(0..lead).map(|_| view! { <span aria-hidden="true"></span> }).collect_view()}
                    {(1..=days_in_month(m.year, m.month)).map(one).collect_view()}
                </div>
            }
        }
    }

    fn months(self, lang: Lang) -> impl IntoView {
        let one = move |n: u8| {
            let at = move || Day {
                month: n,
                ..self.month.get()
            };
            let on = Memo::new(move |_| self.month.get().month == n);
            let off = move || {
                let (first, last) = self.edges();
                kept_within(at(), first, last) != at()
            };
            view! {
                <button type="button" class="dt-day dt-month t-body" class:dt-day-on=on disabled=off
                    aria-pressed=move || on.get().to_string()
                    on:click=move |_| self.picked(untrack(at), self.month_word)>{month_name(n, lang)}</button>
            }
        };
        view! { <div class="dt-months">{(1..=12).map(one).collect_view()}</div> }
    }

    fn years(self) -> impl IntoView {
        let shown = self.month.get_untracked();
        let (first, last) = self.edges_untracked();
        let list = NodeRef::<html::Div>::new();
        // It opens with the chosen year in the middle.
        Effect::new(move |_| {
            let Some(l) = list.get() else { return };
            request_animation_frame(move || {
                if let Ok(Some(on)) = l.query_selector(".dt-day-on") {
                    let (l_box, on_box) =
                        (l.get_bounding_client_rect(), on.get_bounding_client_rect());
                    let off = on_box.top() - l_box.top() - (l_box.height() - on_box.height()) / 2.0;
                    l.set_scroll_top(l.scroll_top() + off.round() as i32);
                }
            });
        });
        let one = move |y: i32| {
            let on = y == shown.year;
            view! {
                <button type="button" class="dt-day dt-year t-body" class:dt-day-on=on aria-pressed=on.to_string()
                    on:click=move |_| self.picked(Day { year: y, ..shown }, self.year_word)>{y.to_string()}</button>
            }
        };
        view! {
            <div class="dt-years" node_ref=list>
                {years(shown.year, device_today().year, first, last).into_iter().map(one).collect_view()}
            </div>
        }
    }
}

/// A sheet to pick one day in, or none.
#[component]
pub fn DaySheet(
    open: RwSignal<bool>,
    day: RwSignal<String>,
    /// The first day and the last that can be picked, "" for no such day.
    #[prop(optional, into)]
    within: Signal<(String, String)>,
    /// The button for no day, when none is an answer.
    #[prop(optional_no_strip)]
    none: Option<&'static str>,
    /// The day it opens on when none is picked; today when it isn't given.
    #[prop(optional, into)]
    today: String,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let cal = Calendar::new(within);
    Effect::new(move |_| {
        if open.get() {
            day.with_untracked(|d| cal.open_at(if d.is_empty() { &today } else { d }));
        }
    });
    let pick = Callback::new(move |d: String| {
        day.set(d);
        open.set(false);
    });
    let body = move || {
        view! { <div class="dt">{cal.body(day.into(), Signal::stored(Vec::new()), pick)}</div> }
    };
    let title = Signal::derive(move || t(ui.lang.get(), "ws-date", None));
    let words = ViewFn::from(move || cal.title());
    let arrows = ViewFn::from(move || cal.arrows());
    match none {
        Some(none) => view! {
            <Sheet open=open title=title form=true wide=true title_view=words title_end=arrows
                actions=Box::new(move || view! {
                    <Button label=Signal::derive(move || t(ui.lang.get(), none, None)) kind=ButtonKind::Quiet
                        on_click=Callback::new(move |_| pick.run(String::new())) />
                }.into_any())>
                {body()}
            </Sheet>
        }
        .into_any(),
        None => view! {
            <Sheet open=open title=title form=true wide=true title_view=words title_end=arrows>{body()}</Sheet>
        }
        .into_any(),
    }
}

/// A form's date: what was picked, written out, and the calendar when it is pressed.
#[component]
pub fn DateField(
    #[prop(into)] label: Signal<String>,
    value: RwSignal<String>,
    #[prop(optional, into)] helper: Option<Signal<String>>,
    #[prop(optional, into)] error: Signal<Option<String>>,
    /// The answer will lock once saved (the open lock of [`super::TextField`]).
    #[prop(optional)]
    locks: bool,
    /// It has to be answered: no button for no day.
    #[prop(optional)]
    required: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let open = RwSignal::new(false);
    let id = next_id("date");
    let note_id = format!("{id}-note");
    let has_error = Signal::derive(move || error.with(Option::is_some));
    let note = move || {
        error
            .get()
            .or_else(|| helper.map(|h| h.get()))
            .filter(|n| !n.is_empty())
    };
    let shown = move || {
        value.with(|v| Day::parse(v).map_or_else(|| v.clone(), |d| d.format(ui.lang.get())))
    };
    view! {
        <div class="field">
            <label class="field-label t-label" for=id.clone()>
                {label}
                {locks.then(|| view! { <IconView icon=Icon::LockOpen size=16 /> })}
            </label>
            <button type="button" id=id class="field-box field-select t-body" class:field-error=has_error
                aria-haspopup="dialog" aria-invalid=move || has_error.get().then_some("true")
                aria-describedby=note_id.clone()
                aria-label=move || format!("{}: {}", label.get(), shown()) on:click=move |_| open.set(true)>
                <span class="field-input">{shown}</span>
                <IconView icon=Icon::ChevronDown size=20 />
            </button>
            <Show when=move || note().is_some()>
                <p id=note_id.clone() class="field-note t-caption" class:field-note-error=has_error>{note}</p>
            </Show>
        </div>
        <DaySheet open=open day=value none=(!required).then_some("ln-no-date") />
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(s: &str) -> Option<Day> {
        Day::parse(s)
    }

    #[test]
    fn a_month_stays_where_days_can_be_picked() {
        let (first, last) = (day("2026-12-09"), day("2027-03-02"));
        let kept = |s: &str| kept_within(day(s).unwrap(), first, last).iso();
        assert_eq!(kept("2026-01-20"), "2026-12-01");
        assert_eq!(kept("2026-12-30"), "2026-12-01");
        assert_eq!(kept("2027-02-14"), "2027-02-01");
        assert_eq!(kept("2027-12-14"), "2027-03-01");
        assert_eq!(
            kept_within(day("1999-05-04").unwrap(), None, None).iso(),
            "1999-05-01"
        );
    }

    #[test]
    fn the_years_hold_a_birthday_and_what_is_shown() {
        let all = years(2026, 2026, None, None);
        assert_eq!((all[0], all[all.len() - 1]), (1926, 2046));
        assert_eq!(years(1890, 2026, None, None)[0], 1890);
        assert_eq!(
            years(2026, 2026, day("2025-10-01"), day("2027-01-05")),
            [2025, 2026, 2027]
        );
    }
}
