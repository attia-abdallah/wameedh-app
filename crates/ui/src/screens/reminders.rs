//! P2.10 Reminders (80:882, PC 142:53502): the two that go by themselves, when the next ones
//! do, and one now. P2.11 (80:922, PC 453:275653): the answer of whoever is reminded.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::reminders::{MyReminder, NextReminder, Reminders};

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, ListCard, ListRow, RowEnd, Sheet, SkeletonRow, Switch, TextField,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::contacts::{not_loaded, offline_line};
use crate::screens::door::Head;
use crate::shared::load::Load;

pub type RemindersState = Load<Reminders>;

fn comma(lang: Lang) -> &'static str {
    if lang == Lang::Ar { "، " } else { ", " }
}

fn with(pairs: &[(&'static str, String)]) -> FluentArgs<'static> {
    let mut a = FluentArgs::new();
    for (k, v) in pairs {
        a.set(*k, v.clone());
    }
    a
}

/// "Mon 7 Dec, 14:00 and Tue 8 Dec, 13:00": the ones turned on that didn't go yet.
pub fn when(lang: Lang, r: &Reminders, next: &NextReminder) -> Option<String> {
    let said = |at: &Option<String>| {
        let at = at.as_deref()?;
        let day = Day::parse(at.get(..10)?)?.short_with_weekday(lang);
        Some(format!("{day}{}{}", comma(lang), at.get(11..16)?))
    };
    let day = said(&next.day_at).filter(|_| r.day);
    let hour = said(&next.hour_at).filter(|_| r.hour);
    match (day, hour) {
        (Some(a), Some(b)) => Some(t(
            lang,
            "rm-both",
            Some(&with(&[("first", a), ("second", b)])),
        )),
        (a, b) => a.or(b),
    }
}

/// "Embedded Systems, tomorrow at 14:00".
pub fn sheet_title(lang: Lang, r: &MyReminder) -> String {
    let today = Day::parse(&r.today);
    let day = r.day.as_deref().and_then(Day::parse).map(|d| match today {
        Some(n) if d == n => t(lang, "wpg-in-today", None),
        Some(n) if d == n.add_days(1) => t(lang, "wpg-in-tomorrow", None),
        _ => d.short_with_weekday(lang),
    });
    let Some(day) = day else {
        return r.name.clone();
    };
    match &r.starts {
        Some(at) => t(
            lang,
            "rm-title-at",
            Some(&with(&[
                ("name", r.name.clone()),
                ("day", day),
                ("time", at.clone()),
            ])),
        ),
        None => format!("{}{}{day}", r.name, comma(lang)),
    }
}

#[component]
pub fn RemindersPage(
    #[prop(into)] state: Signal<RemindersState>,
    /// A day before, an hour before.
    on_change: Callback<(bool, bool)>,
    on_now: Callback<()>,
    #[prop(into)] sending: Signal<bool>,
    #[prop(into)] sent: Signal<Option<u32>>,
    /// What wasn't done, and its code.
    #[prop(into)]
    failed: Signal<Option<(&'static str, String)>>,
    #[prop(into)] offline: Signal<bool>,
    #[prop(into)] loaded_at: Signal<Option<String>>,
    on_retry: Callback<()>,
    on_back: Callback<()>,
    phone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |key: &'static str| Signal::derive(move || t(ui.lang.get(), key, None));
    let all = Memo::new(move |_| match state.get() {
        Load::Ready(r) => r,
        _ => Reminders::default(),
    });
    let ready = Memo::new(move |_| state.with(|s| matches!(s, Load::Ready(_))));
    let still = Signal::derive(move || offline.get() || !all.with(|a| a.may_edit));
    // The switches follow the database, and ask it.
    let day = RwSignal::new(true);
    let hour = RwSignal::new(true);
    Effect::new(move |_| {
        let (d, h) = all.with(|a| (a.day, a.hour));
        if ready.get() {
            if day.get_untracked() != d {
                day.set(d);
            }
            if hour.get_untracked() != h {
                hour.set(h);
            }
        }
    });
    Effect::new(move |was: Option<(bool, bool)>| {
        let now = (day.get(), hour.get());
        if ready.get_untracked()
            && was.is_some_and(|w| w != now)
            && all.with_untracked(|a| (a.day, a.hour)) != now
        {
            on_change.run(now);
        }
        now
    });
    let note = move || {
        let lang = ui.lang.get();
        if let Some((key, code)) = failed.get() {
            let words = t(lang, key, Some(&with(&[("code", code)])));
            return Some(
                view! {
                    <p class="form-message form-message-error t-label-regular" role="alert">
                        <IconView icon=Icon::Alert size=18 /><span>{words}</span>
                    </p>
                }
                .into_any(),
            );
        }
        sent.get().map(|n| {
            let mut a = FluentArgs::new();
            a.set("n", n);
            a.set(
                "session",
                all.with(|r| r.next.as_ref().map_or(1, |x| x.n)).to_string(),
            );
            let words = t(lang, "rm-sent", Some(&a));
            view! {
                <p class="form-message form-message-success t-label-regular" role="status">
                    <IconView icon=Icon::Check size=18 /><span>{words}</span>
                </p>
            }
            .into_any()
        })
    };
    let row = move |key: &'static str, on: RwSignal<bool>| {
        view! {
            <div class="rs-hold">
                <span class="t-body">{tr(key)}</span>
                <Switch on=on label=tr(key) disabled=still />
            </div>
        }
    };
    let next = move || {
        let lang = ui.lang.get();
        let r = all.get();
        let Some(x) = r.next.clone() else {
            return view! { <p class="mw-line t-body">{t(lang, "rm-over", None)}</p> }.into_any();
        };
        let title = t(lang, "dr-session", Some(&with(&[("n", x.n.to_string())])));
        let at = when(lang, &r, &x).unwrap_or_else(|| t(lang, "rm-none", None));
        view! {
            <section class="wms-sent">
                <h2 class="t-headline">{t(lang, "rm-next", None)}</h2>
                <ListCard>
                    {if phone {
                        view! { <ListRow title=title caption=at end=RowEnd::Nothing /> }.into_any()
                    } else {
                        view! { <ListRow title=title end=RowEnd::Value(at.into()) /> }.into_any()
                    }}
                </ListCard>
            </section>
            {(r.reaches == 0).then(|| view! { <p class="mw-line t-body">{t(lang, "rm-nobody", None)}</p> })}
        }
        .into_any()
    };
    view! {
        <div class="wm mw" class:wm-phone=phone>
            <Head title=tr("rm-title") on_back=on_back phone=phone />
            {move || offline.get().then(|| offline_line(ui.lang.get(), loaded_at.get()))}
            {move || match state.get() {
                Load::Loading => Some(view! {
                    <div class="wm-loading">{(0..3).map(|_| view! { <SkeletonRow /> }).collect_view()}</div>
                }.into_any()),
                Load::Error(code) => Some(not_loaded(ui.lang.get(), "rm-error", code, on_retry)),
                Load::Ready(_) => None,
            }}
            <Show when=move || ready.get()>
                {note}
                {row("rm-day", day)}
                {row("rm-hour", hour)}
                {next}
                <Show when=move || all.with(|a| a.may_edit && a.next.is_some() && a.reaches > 0)>
                    <div class="rm-now">
                        <Button label=tr("rm-now") kind=ButtonKind::Secondary busy=sending
                            disabled=offline on_click=on_now />
                    </div>
                </Show>
            </Show>
        </div>
    }
}

/// P2.11: opened from the reminder, over whatever page is there.
#[component]
pub fn ReminderSheet(
    open: RwSignal<bool>,
    #[prop(into)] reminder: Signal<Load<MyReminder>>,
    note: RwSignal<String>,
    /// Whether they come. The answer is kept and sent later when there is no connection.
    on_answer: Callback<bool>,
    /// The answer waits for a connection.
    #[prop(into)]
    waits: Signal<bool>,
    #[prop(into)] sending: Signal<bool>,
    #[prop(into)] failed: Signal<Option<String>>,
    on_retry: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |key: &'static str| Signal::derive(move || t(ui.lang.get(), key, None));
    let mine = Memo::new(move |_| match reminder.get() {
        Load::Ready(r) => Some(r),
        _ => None,
    });
    let changing = RwSignal::new(false);
    Effect::new(move |_| {
        mine.track();
        changing.set(false);
    });
    let title = Signal::derive(move || {
        let lang = ui.lang.get();
        mine.get()
            .map_or_else(|| t(lang, "rm-sheet", None), |r| sheet_title(lang, &r))
    });
    let place = move |lang: Lang, r: &MyReminder| {
        let n = r.n.to_string();
        match &r.room {
            Some(room) => t(
                lang,
                "rm-in",
                Some(&with(&[("n", n), ("room", room.clone())])),
            ),
            None => t(lang, "dr-session", Some(&with(&[("n", n)]))),
        }
    };
    let body = move || {
        let lang = ui.lang.get();
        let r = match reminder.get() {
            Load::Loading => return view! { <SkeletonRow /> }.into_any(),
            Load::Error(code) => return not_loaded(lang, "rm-sheet-error", code, on_retry),
            Load::Ready(r) => r,
        };
        if r.over {
            return view! { <p class="mw-line t-body">{t(lang, "rm-too-late", None)}</p> }
                .into_any();
        }
        if let (Some(coming), false) = (r.coming, changing.get()) {
            let said = t(lang, if coming { "rm-thanks" } else { "rm-sorry" }, None);
            return view! {
                <p class="mw-line t-body">{said}</p>
                {waits.get().then(|| view! {
                    <p class="form-message t-label-regular" role="status">
                        <IconView icon=Icon::Offline size=18 /><span>{t(lang, "rm-waits", None)}</span>
                    </p>
                })}
                <div class="rm-change">
                    <Button label=tr("rm-change") kind=ButtonKind::Secondary on_click=Callback::new(move |()| changing.set(true)) />
                </div>
            }
            .into_any();
        }
        view! {
            {failed.get().map(|code| view! {
                <p class="form-message form-message-error t-label-regular" role="alert">
                    <IconView icon=Icon::Alert size=18 /><span>{t(lang, "rm-not-saved", Some(&with(&[("code", code)])))}</span>
                </p>
            })}
            {waits.get().then(|| view! {
                <p class="form-message t-label-regular" role="status">
                    <IconView icon=Icon::Offline size=18 /><span>{t(lang, "rm-waits", None)}</span>
                </p>
            })}
            <p class="mw-line t-body">{place(lang, &r)}</p>
            <div class="rm-answers">
                <Button label=tr("rm-coming") kind=ButtonKind::Primary busy=sending on_click=Callback::new(move |()| on_answer.run(true)) />
                <Button label=tr("rm-cant") kind=ButtonKind::Secondary disabled=sending on_click=Callback::new(move |()| on_answer.run(false)) />
            </div>
            <TextField label=tr("rm-note") value=note />
        }
        .into_any()
    };
    view! {
        <Sheet open=open title=title form=true>{body}</Sheet>
    }
}

#[cfg(debug_assertions)]
#[component]
pub fn RemindersPreview(state: String) -> impl IntoView {
    let k = state.clone();
    let now = Signal::derive(move || match k.as_str() {
        "loading" => Load::Loading,
        "error" => Load::Error("D-503".into()),
        _ => Load::Ready(Reminders {
            id: "w".into(),
            name: "Embedded Systems".into(),
            may_edit: k != "readonly",
            day: k != "off",
            hour: k != "off",
            reaches: if k == "nobody" { 0 } else { 24 },
            next: (k != "over").then(|| NextReminder {
                session: "s1".into(),
                n: 1,
                day: "2026-12-08".into(),
                starts: Some("14:00".into()),
                day_at: Some("2026-12-07T14:00".into()),
                hour_at: Some("2026-12-08T13:00".into()),
            }),
        }),
    });
    let is = |s: &str| state == s;
    let (offline, sending, sent) = (is("offline"), is("sending"), is("sent").then_some(24));
    let failed = is("notsent").then(|| ("rm-not-sent", "D-503".to_string()));
    crate::screens::door::sample::framed("workshop-management", move |phone| {
        view! {
            <RemindersPage state=now sending=Signal::stored(sending) sent=Signal::stored(sent)
                failed=Signal::stored(failed.clone()) offline=Signal::stored(offline)
                loaded_at=Signal::stored(Some("09:40".to_string())) phone=phone
                on_change=Callback::new(|_| ()) on_now=Callback::new(|()| ())
                on_retry=Callback::new(|()| ()) on_back=Callback::new(|()| ()) />
        }
        .into_any()
    })
}

#[cfg(debug_assertions)]
#[component]
pub fn ReminderSheetPreview(state: String) -> impl IntoView {
    let k = state.clone();
    let ui = expect_context::<Ui>();
    let ar = ui.lang.get_untracked() == Lang::Ar;
    let now = Signal::derive(move || match k.as_str() {
        "loading" => Load::Loading,
        "error" => Load::Error("D-503".into()),
        _ => Load::Ready(MyReminder {
            session: "s1".into(),
            n: 1,
            name: if ar {
                "الأنظمة المدمجة"
            } else {
                "Embedded Systems"
            }
            .into(),
            slug: "embedded-systems".into(),
            today: "2026-12-07".into(),
            day: Some("2026-12-08".into()),
            starts: Some("14:00".into()),
            room: Some("A103".into()),
            over: k == "late",
            coming: match k.as_str() {
                "answered" | "kept" => Some(true),
                "cant" => Some(false),
                _ => None,
            },
            note: None,
        }),
    });
    let waits = matches!(state.as_str(), "offline" | "kept");
    let failed = (state == "notsaved").then(|| "D-500".to_string());
    crate::screens::door::sample::framed("workshops", move |_| {
        view! {
            <ReminderSheet open=RwSignal::new(true) reminder=now note=RwSignal::new(String::new())
                on_answer=Callback::new(|_| ()) waits=Signal::stored(waits) sending=Signal::stored(false)
                failed=Signal::stored(failed.clone()) on_retry=Callback::new(|()| ()) />
        }
        .into_any()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain(s: String) -> String {
        s.replace(['\u{2068}', '\u{2069}'], "")
    }

    #[test]
    fn when_the_next_ones_go() {
        let mut r = Reminders {
            day: true,
            hour: true,
            ..Reminders::default()
        };
        let next = NextReminder {
            day_at: Some("2026-12-07T14:00".into()),
            hour_at: Some("2026-12-08T13:00".into()),
            ..NextReminder::default()
        };
        assert_eq!(
            when(Lang::En, &r, &next).map(plain).as_deref(),
            Some("Mon 7 Dec, 14:00 and Tue 8 Dec, 13:00")
        );
        r.day = false;
        assert_eq!(
            when(Lang::En, &r, &next).map(plain).as_deref(),
            Some("Tue 8 Dec, 13:00")
        );
        r.hour = false;
        assert_eq!(when(Lang::En, &r, &next), None);
    }

    #[test]
    fn the_sheet_says_when() {
        let r = MyReminder {
            name: "Embedded Systems".into(),
            today: "2026-12-07".into(),
            day: Some("2026-12-08".into()),
            starts: Some("14:00".into()),
            ..MyReminder::default()
        };
        assert_eq!(
            plain(sheet_title(Lang::En, &r)),
            "Embedded Systems, tomorrow at 14:00"
        );
    }
}
