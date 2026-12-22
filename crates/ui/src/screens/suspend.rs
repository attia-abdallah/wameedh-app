//! P0.36 Suspend or ban (PC 34:4627 to 134:23825, phone 455:21567 to 456:364): from the
//! person's page, the president or the app admin suspends someone until a date, or bans
//! them, with a reason shown to them (R12, P0.22). Done: the page says so, with "End the
//! suspension now".
//!
//! "Removed from the Telegram group and the Discord server" is said only for someone
//! who linked them (phase 2), so it never claims what didn't happen.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, ChoiceGroup, ChoiceOption, Select, SelectOption, Sheet, TextArea,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SuspendState {
    Idle,
    Sending,
    Failed(String),
}

/// What Suspend or Ban sends: until None is a ban.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SuspendRequest {
    pub until: Option<String>,
    pub reason: String,
}

/// How long a suspension can run, from today: a week, two, a month, three, six.
pub const LENGTHS: [i64; 5] = [7, 14, 30, 90, 180];

/// `today` plus `days`, as YYYY-MM-DD.
pub fn add_days(today: (i32, u32, u32), days: i64) -> String {
    let d = days_from_civil(today.0, today.1, today.2) + days;
    let (y, m, dd) = civil_from_days(d);
    format!("{y:04}-{m:02}-{dd:02}")
}

// Howard Hinnant's day arithmetic, so the dates need no clock library.
fn days_from_civil(y: i32, m: u32, d: u32) -> i64 {
    let y = i64::from(y) - i64::from(m <= 2);
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let m = i64::from(m);
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + i64::from(d) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

fn first_name(full: &str) -> String {
    full.split_whitespace()
        .next()
        .unwrap_or_default()
        .to_string()
}

fn show_day(lang: Lang, iso: &str) -> String {
    Day::parse(iso)
        .map(|d| d.format(lang))
        .unwrap_or_else(|| iso.to_string())
}

#[component]
pub fn SuspendSheet(
    open: RwSignal<bool>,
    #[prop(into)] name: Signal<String>,
    /// From the person's Gender: "female", "male", or none (neutral words).
    #[prop(into)]
    gender: Signal<Option<String>>,
    /// They linked Telegram or Discord (phase 2): only then is removal said.
    #[prop(optional, into)]
    linked: Signal<bool>,
    today: (i32, u32, u32),
    state: RwSignal<SuspendState>,
    on_send: Callback<SuspendRequest>,
    /// Starts on Ban (debug page only).
    #[prop(optional)]
    start_ban: bool,
    #[prop(optional)] start_reason: Option<String>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let kind = RwSignal::new(if start_ban { "ban" } else { "suspend" }.to_string());
    let until = RwSignal::new(add_days(today, 30));
    let reason = RwSignal::new(start_reason.unwrap_or_default());
    let reason_error = RwSignal::new(None::<String>);
    let ban = move || kind.get() == "ban";
    let g = move || gender.get().unwrap_or_else(|| "other".into());

    let title = Signal::derive(move || {
        let mut a = FluentArgs::new();
        a.set("name", name.get());
        t(
            ui.lang.get(),
            if ban() {
                "suspend-ban-title"
            } else {
                "suspend-title"
            },
            Some(&a),
        )
    });
    let kinds = Signal::derive(move || {
        let lang = ui.lang.get();
        vec![
            ChoiceOption {
                value: "suspend".into(),
                label: t(lang, "suspend-until-date", None),
            },
            ChoiceOption {
                value: "ban".into(),
                label: t(lang, "suspend-ban", None),
            },
        ]
    });
    let dates = Signal::derive(move || {
        let lang = ui.lang.get();
        LENGTHS
            .iter()
            .map(|&d| {
                let iso = add_days(today, d);
                SelectOption {
                    label: show_day(lang, &iso),
                    value: iso,
                }
            })
            .collect::<Vec<_>>()
    });
    let reason_label = Signal::derive(move || {
        let mut a = FluentArgs::new();
        a.set("gender", g());
        t(ui.lang.get(), "suspend-reason", Some(&a))
    });
    let happens = move || {
        let lang = ui.lang.get();
        let mut a = FluentArgs::new();
        a.set("gender", g());
        let mut lines = vec![t(lang, "suspend-happens-logout", Some(&a))];
        if linked.get() {
            lines.push(t(lang, "suspend-happens-chats", None));
        }
        lines.push(t(lang, "suspend-happens-applications", Some(&a)));
        lines
            .into_iter()
            .map(|l| view! { <li class="t-body">{l}</li> })
            .collect_view()
    };
    let banner = move || match state.get() {
        SuspendState::Failed(code) => {
            let mut a = FluentArgs::new();
            a.set("code", code);
            let key = if ban() {
                "suspend-ban-failed"
            } else {
                "suspend-failed"
            };
            Some(view! {
                <p class="form-message form-message-error t-label-regular suspend-banner" role="alert">
                    <IconView icon=Icon::Alert size=18 />
                    <span>{t(ui.lang.get(), key, Some(&a))}</span>
                </p>
            })
        }
        _ => None,
    };
    let send = Callback::new(move |_| {
        let r = reason.get_untracked().trim().to_string();
        if r.is_empty() {
            reason_error.set(Some(t(
                ui.lang.get_untracked(),
                "suspend-reason-needed",
                None,
            )));
            return;
        }
        reason_error.set(None);
        on_send.run(SuspendRequest {
            until: (kind.get_untracked() != "ban").then(|| until.get_untracked()),
            reason: r,
        });
    });
    let action = Signal::derive(move || {
        t(
            ui.lang.get(),
            if ban() { "suspend-ban" } else { "suspend-do" },
            None,
        )
    });

    view! {
        <Sheet open=open title=title form=true wide=true
            actions=Box::new(move || view! {
                <Button label=tr("give-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |_| open.set(false)) />
                <Button label=action kind=ButtonKind::Destructive
                    busy=Signal::derive(move || state.get() == SuspendState::Sending) on_click=send />
            }.into_any())>
            {banner}
            <div class="suspend-kind">
                <ChoiceGroup label=tr("suspend-kind") options=kinds value=kind />
            </div>
            <Show when=move || !ban()>
                <Select label=tr("suspend-until") options=dates value=until />
            </Show>
            <div class="suspend-reason">
                <TextArea label=reason_label value=reason error=Signal::derive(move || reason_error.get()) />
            </div>
            <div class="suspend-happens">
                <p class="t-label">{tr("suspend-happens")}</p>
                <ul>{happens}</ul>
            </div>
        </Sheet>
    }
}

/// On the person's page once suspended or banned (134:23685, 456:364).
#[component]
pub fn StandingNotice(
    #[prop(into)] name: Signal<String>,
    #[prop(into)] gender: Signal<Option<String>>,
    /// YYYY-MM-DD, or none for a ban.
    #[prop(into)]
    until: Signal<Option<String>>,
    #[prop(optional, into)] linked: Signal<bool>,
    #[prop(into)] ending: Signal<bool>,
    on_end: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let text = move || {
        let lang = ui.lang.get();
        let mut a = FluentArgs::new();
        a.set("first", first_name(&name.get()));
        a.set("gender", gender.get().unwrap_or_else(|| "other".into()));
        let key = match (until.get(), linked.get()) {
            (Some(day), chats) => {
                a.set("until", show_day(lang, &day));
                if chats {
                    "suspend-done-chats"
                } else {
                    "suspend-done"
                }
            }
            (None, true) => "suspend-banned-chats",
            (None, false) => "suspend-banned",
        };
        t(lang, key, Some(&a))
    };
    let end_label = Signal::derive(move || {
        let key = if until.get().is_some() {
            "suspend-end"
        } else {
            "suspend-end-ban"
        };
        t(ui.lang.get(), key, None)
    });
    view! {
        <div class="suspend-notice">
            <p class="form-message form-message-success t-label-regular" role="status">
                <IconView icon=Icon::Check size=18 />
                <span>{text}</span>
            </p>
            <div>
                <Button label=end_label kind=ButtonKind::Secondary busy=ending on_click=on_end />
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn days_add_across_months_and_years() {
        assert_eq!(add_days((2026, 12, 14), 30), "2027-01-13");
        assert_eq!(add_days((2027, 2, 27), 2), "2027-03-01");
        assert_eq!(add_days((2028, 2, 28), 1), "2028-02-29");
    }
}

/// Debug page: `#suspend-{full,ban,suspending,error,done}`, Figma's Amina Belkacem with
/// Telegram and Discord linked, today 4 Dec 2026 so a month runs to 3 Jan 2027.
#[cfg(debug_assertions)]
#[component]
pub fn SuspendPreview(state: String) -> impl IntoView {
    use crate::screens::shell::{PcShell, Tool, use_pc};
    let today = (2026, 12, 4);
    let reason = "Repeated no-shows at workshops she applied to.".to_string();
    let done = state == "done";
    let sheet_state = RwSignal::new(match state.as_str() {
        "suspending" => SuspendState::Sending,
        "error" => SuspendState::Failed("D-500".into()),
        _ => SuspendState::Idle,
    });
    let open = RwSignal::new(!done);
    let ban = state == "ban";
    let reason = StoredValue::new(reason);
    let screen = move |phone: bool| {
        view! {
            <div class="person" class:person-phone=phone>
                <header class="person-head">
                    <div class="person-name"><h1 class="t-large-title">"Amina Belkacem"</h1></div>
                </header>
                {done.then(|| view! {
                    <StandingNotice name="Amina Belkacem".to_string() gender=Some("female".to_string())
                        until=Some("2027-01-03".to_string()) linked=true ending=false on_end=Callback::new(|_| ()) />
                })}
                <SuspendSheet open=open name="Amina Belkacem".to_string() gender=Some("female".to_string())
                    linked=true today=today state=sheet_state on_send=Callback::new(|_| ())
                    start_ban=ban start_reason=reason.get_value() />
            </div>
        }
    };
    let pc = use_pc();
    view! {
        <Show when=move || pc.get() fallback=move || screen(true)>
            <PcShell expanded=RwSignal::new(true)
                tools=Signal::stored(vec![Tool::People, Tool::WorkshopManagement, Tool::CheckIn, Tool::Media, Tool::Logistics])
                selected=RwSignal::new("people")>
                {screen(false)}
            </PcShell>
        </Show>
    }
}
