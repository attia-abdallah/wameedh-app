//! Making and sending the year recaps (P8.06) and their templates (P8.11), from People: reads a
//! year, saves the day and the dates as they change, makes them step by step, sends them.

use super::{Nav, Route, Screen, recap, recap_editor};
use crate::controls::menu::split_many;
use crate::screens::recap_admin::{AdminActs, AdminLook, AdminState, RecapAdminPage};
use crate::shared::load::Load;
use leptos::prelude::*;
use wameedh_core::ErrorCode;
use wameedh_core::date::Day;
use wameedh_supa::Supa;
use wameedh_supa::auth::Session;
use wameedh_supa::recap::NewTemplate;

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    pub open: Callback<()>,
    /// Whether this account sees it.
    pub sees: Signal<bool>,
    pub screen: Screen,
}

/// How long to wait before asking for the next ones to be made.
const NEXT_MS: u64 = 400;

fn today() -> Day {
    let now = js_sys::Date::new_0();
    Day {
        year: now.get_full_year() as i32,
        month: now.get_month() as u8 + 1,
        day: now.get_date() as u8,
    }
}

pub fn start(nav: Nav, editor: recap_editor::Section) -> Section {
    let Nav {
        account,
        offline,
        route,
        ..
    } = nav;
    let state = RwSignal::new(AdminState::Loading);
    let look = AdminLook::new();
    let user = move || {
        account
            .session
            .with(|s| s.as_ref().map(|s| s.user.id.clone()))
    };
    let sees = Signal::derive(move || account.powers.with(|p| p.sees("points")));
    // The turn of the last reading: an older answer isn't shown.
    let turn = StoredValue::new(0_u32);
    let load = move |year: Option<i32>, fill: bool| {
        turn.update_value(|t| *t += 1);
        let mine = turn.get_value();
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.recap_admin(&s, year).await,
                Err(code) => Err(code),
            };
            if turn.try_get_value() != Some(mine) {
                return;
            }
            if let Ok(a) = &got {
                if fill {
                    look.fill(a);
                }
                if look.person.with_untracked(String::is_empty)
                    && let Some(p) = a.folk.iter().find(|p| p.gets).or(a.folk.first())
                {
                    look.person.set(p.id.clone());
                }
            }
            // One that was read stays when reading it again doesn't work.
            if got.is_ok() || !state.with_untracked(|s| matches!(s, Load::Ready(_))) {
                state.set(got.into());
            }
        });
    };
    let year = move || {
        state.with_untracked(|s| match s {
            Load::Ready(a) => Some(a.year),
            _ => None,
        })
    };
    let again = move |fill: bool| load(untrack(year), fill);
    Effect::new(move |was: Option<Option<String>>| {
        let who = user();
        if was.is_some_and(|w| w != who) {
            state.set(Load::Loading);
            look.person.set(String::new());
            look.templates.set(false);
        }
        who
    });
    let on = Memo::new(move |_| {
        route.get() == Route::RecapAdmin && sees.get() && user().is_some() && !offline.get()
    });
    Effect::new(move |_| {
        if on.get() {
            untrack(|| again(true));
        }
    });
    // Another year.
    Effect::new(move |_| {
        let asked = look.year.get().parse::<i32>().ok();
        if let (Some(y), Some(now)) = (asked, untrack(year))
            && y != now
        {
            look.failed.set(None);
            load(Some(y), true);
        }
    });
    // Whose is shown beside: asked again when the year or the templates change.
    let stands = Memo::new(move |_| {
        state.with(|s| match s {
            Load::Ready(a) => Some((a.year, a.templates.clone())),
            _ => None,
        })
    });
    let read_theirs = move || {
        let (Some(y), person) = (untrack(year), look.person.get_untracked()) else {
            return;
        };
        if person.is_empty() {
            return;
        }
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.recap_of(&s, &person, y, None).await,
                Err(code) => Err(code),
            };
            if look.person.try_get_untracked().as_ref() == Some(&person) && untrack(year) == Some(y)
            {
                look.theirs.set(got.into());
            }
        });
    };
    Effect::new(move |was: Option<String>| {
        let who = look.person.get();
        if stands.with(Option::is_some) && on.get() {
            if was.as_ref() != Some(&who) {
                look.step.set(0);
                look.theirs.set(Load::Loading);
            }
            untrack(read_theirs);
        }
        who
    });

    // One thing at a time: asks, then says what didn't work, and reads again.
    fn ask<T: 'static>(
        nav: Nav,
        look: AdminLook,
        wrong: &'static str,
        what: impl AsyncFnOnce(Supa, Session) -> Result<T, ErrorCode> + 'static,
        then: impl FnOnce(bool) + 'static,
    ) {
        if look.busy.get_untracked() {
            return;
        }
        look.busy.set(true);
        look.failed.set(None);
        leptos::task::spawn_local(async move {
            let got = match nav.account.server() {
                Ok((supa, s)) => what(supa, s).await,
                Err(code) => Err(code),
            };
            look.busy.set(false);
            let ok = got.is_ok();
            if let Err(code) = got {
                look.failed.set(Some((wrong, code.as_str().into())));
            }
            then(ok);
        });
    }

    // The day it goes out and the dates it shows: saved when they differ from what is.
    Effect::new(move |_| {
        let (day, time) = (look.send_day.get(), look.send_time.get());
        let days = look.visible.with(|v| v == "days");
        let (from, until) = (look.from.get(), look.until.get());
        let Some((y, send, a, b)) = state.with_untracked(|s| match s {
            Load::Ready(a) if a.may && look.year.with_untracked(|y| *y == a.year.to_string()) => {
                Some((
                    a.year,
                    a.send_on
                        .as_ref()
                        .map(|s| s.chars().take(16).collect::<String>()),
                    a.from.clone().unwrap_or_default(),
                    a.until.clone().unwrap_or_default(),
                ))
            }
            _ => None,
        }) else {
            return;
        };
        if days && (from.is_empty() || until.is_empty()) {
            // From the day it goes out, for a month.
            let first = Day::parse(&day).unwrap_or_else(today);
            look.from.set(first.iso());
            look.until.set(first.add_days(33).iso());
            return;
        }
        let (from, until) = if days {
            (from, until)
        } else {
            Default::default()
        };
        let asked = (!day.is_empty()).then(|| {
            let at = if time.is_empty() { "10:00" } else { &time };
            format!("{day}T{at}")
        });
        if asked == send && from == a && until == b {
            return;
        }
        // A last day before the first one: the first gives way.
        if days && from > until {
            look.until.set(from);
            return;
        }
        ask(
            nav,
            look,
            "rca-not-saved",
            async move |supa: Supa, s: Session| {
                let days = days.then_some((from.as_str(), until.as_str()));
                supa.recap_year_save(&s, y, asked.as_deref(), days).await
            },
            move |_| again(true),
        );
    });

    // Making them: a few at each asking, as long as the page is open; the server goes on alone.
    let making = Memo::new(move |_| {
        on.get() && state.with(|s| matches!(s, Load::Ready(a) if a.state == "preparing"))
    });
    let waiting = StoredValue::new(false);
    let more = StoredValue::new(None::<Callback<()>>);
    more.set_value(Some(Callback::new(move |()| {
        if waiting.get_value() || !making.get_untracked() {
            return;
        }
        let Some(y) = untrack(year) else { return };
        waiting.set_value(true);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.recap_prepare(&s, y).await,
                Err(code) => Err(code),
            };
            if waiting.try_set_value(false).is_some() {
                return;
            }
            match got {
                Ok(m) if m.state == "preparing" => state.update(|s| {
                    if let Load::Ready(a) = s
                        && a.year == y
                    {
                        (a.done, a.total) = (m.done, m.total);
                    }
                }),
                Ok(_) => return again(false),
                // The server makes them too: only the count waits.
                Err(_) => {}
            }
            set_timeout(
                move || {
                    if let Some(Some(f)) = more.try_get_value() {
                        f.run(());
                    }
                },
                std::time::Duration::from_millis(NEXT_MS),
            );
        });
    })));
    Effect::new(move |_| {
        if making.get()
            && let Some(f) = more.get_value()
        {
            f.run(());
        }
    });

    let prepare = Callback::new(move |()| {
        let Some(y) = untrack(year) else { return };
        ask(
            nav,
            look,
            "rca-not-made",
            async move |supa: Supa, s: Session| supa.recap_prepare(&s, y).await,
            move |_| again(false),
        );
    });
    let start_again = Callback::new(move |()| {
        let Some(y) = untrack(year) else { return };
        ask(
            nav,
            look,
            "rca-not-saved",
            async move |supa: Supa, s: Session| supa.recap_again(&s, y).await,
            move |_| again(false),
        );
    });
    let send = Callback::new(move |()| {
        let Some(y) = untrack(year) else { return };
        ask(
            nav,
            look,
            "rca-not-sent",
            async move |supa: Supa, s: Session| supa.recap_send(&s, y).await,
            move |_| again(false),
        );
    });
    let add = Callback::new(move |()| {
        look.tried.set(true);
        let Some(y) = untrack(year).filter(|_| look.complete()) else {
            return;
        };
        let who = look.who.get_untracked();
        let new = NewTemplate {
            year: y,
            name: look.name.with_untracked(|n| n.trim().to_string()),
            batch: look
                .batch
                .with_untracked(|b| b.parse().ok())
                .filter(|_| who == "batch"),
            title: Some(look.title.get_untracked()).filter(|_| who == "title"),
            people: if who == "people" {
                look.people.with_untracked(|p| split_many(p))
            } else {
                Vec::new()
            },
            from: Some(look.start.get_untracked()).filter(|f| !f.is_empty()),
            who,
        };
        ask(
            nav,
            look,
            "rca-not-saved",
            async move |supa: Supa, s: Session| supa.recap_template_add(&s, &new).await,
            move |_| {
                look.adding.set(false);
                again(false);
            },
        );
    });
    let order = Callback::new(move |ids: Vec<String>| {
        let Some(y) = untrack(year) else { return };
        // Shown at once; read again after, whatever happened.
        state.update(|s| {
            if let Load::Ready(a) = s {
                a.templates
                    .sort_by_key(|t| ids.iter().position(|i| *i == t.id).unwrap_or(usize::MAX));
            }
        });
        ask(
            nav,
            look,
            "rca-not-saved",
            async move |supa: Supa, s: Session| supa.recap_templates_order(&s, y, &ids).await,
            move |_| again(false),
        );
    });
    let remove = Callback::new(move |id: String| {
        ask(
            nav,
            look,
            "rca-not-saved",
            async move |supa: Supa, s: Session| supa.recap_template_delete(&s, &id).await,
            move |_| {
                look.removing.set(None);
                again(false);
            },
        );
    });
    let acts = AdminActs {
        prepare,
        again: start_again,
        send,
        add,
        order,
        remove,
        template: Callback::new(move |id: String| {
            let found = state.with_untracked(|s| match s {
                Load::Ready(a) => a
                    .templates
                    .iter()
                    .find(|t| t.id == id)
                    .map(|t| (a.year, t.clone())),
                _ => None,
            });
            if let Some((y, t)) = found {
                editor.template.run((y, t, look.person.get_untracked()));
            }
        }),
        edit: Callback::new(move |id: String| {
            if let Some(y) = untrack(year) {
                editor.person.run((y, id));
            }
        }),
        retry: Callback::new(move |()| {
            if state.with_untracked(|s| matches!(s, Load::Ready(_))) {
                look.theirs.set(Load::Loading);
                read_theirs();
            } else {
                state.set(Load::Loading);
                again(true);
            }
        }),
        back: Callback::new(move |()| route.set(Route::Tabs)),
    };
    let pictures = recap::pictures(nav);
    let screen = move |phone: bool| {
        view! {
            <RecapAdminPage state=state look=look acts=acts pictures=pictures offline=offline today=today() phone=phone />
        }
    };
    Section {
        open: Callback::new(move |()| {
            look.templates.set(false);
            look.failed.set(None);
            route.set(Route::RecapAdmin);
        }),
        sees,
        screen: Callback::new(move |phone| screen(phone).into_any()),
    }
}
