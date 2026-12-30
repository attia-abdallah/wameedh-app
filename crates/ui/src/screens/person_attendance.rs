//! P8.04 Reliability record (301:121546, phone 301:122707): how often someone came where
//! they had a place, this year, and each session. An absence is corrected here
//! (301:121797).

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::inactive::{Attendance, Came};

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, ChoiceGroup, ChoiceOption, ListCard, ListRow, RowEnd, Sheet, SkeletonRow,
    StateBlock, TextField,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::certificates_confirm::with;
use crate::screens::contacts::{comma, day};
use crate::shared::load::{Load, load_error};

pub type AttendanceState = Load<Attendance>;

/// An absence as it is corrected: the session, "absent" or "justified", and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fix {
    pub session: String,
    pub status: String,
    pub reason: Option<String>,
}

/// The window that corrects one.
#[derive(Clone, Copy)]
pub struct FixForm {
    pub open: RwSignal<bool>,
    of: RwSignal<Option<Came>>,
    status: RwSignal<String>,
    why: RwSignal<String>,
    pub busy: RwSignal<bool>,
    pub failed: RwSignal<Option<String>>,
}

impl FixForm {
    pub fn new() -> Self {
        Self {
            open: RwSignal::new(false),
            of: RwSignal::new(None),
            status: RwSignal::new(String::new()),
            why: RwSignal::new(String::new()),
            busy: RwSignal::new(false),
            failed: RwSignal::new(None),
        }
    }

    pub fn start(&self, c: &Came) {
        self.of.set(Some(c.clone()));
        self.status
            .set(c.status.clone().unwrap_or_else(|| "absent".into()));
        self.why.set(c.reason.clone().unwrap_or_default());
        self.failed.set(None);
        self.open.set(true);
    }

    #[cfg(debug_assertions)]
    pub fn justified(&self, why: &str) {
        self.status.set("justified".into());
        self.why.set(why.into());
    }

    pub fn written(&self) -> Option<Fix> {
        let status = self.status.get_untracked();
        let why = self.why.get_untracked().trim().to_string();
        Some(Fix {
            session: self.of.get_untracked()?.session,
            reason: (status == "justified" && !why.is_empty()).then_some(why),
            status,
        })
    }
}

impl Default for FixForm {
    fn default() -> Self {
        Self::new()
    }
}

fn of_gender(
    lang: Lang,
    key: &str,
    gender: Option<&str>,
    more: &[(&'static str, String)],
) -> String {
    let mut a = FluentArgs::new();
    a.set("gender", gender.unwrap_or("other").to_string());
    for (k, v) in more {
        a.set(*k, v.clone());
    }
    t(lang, key, Some(&a))
}

/// "Embedded Systems, session 3".
fn session_name(lang: Lang, c: &Came) -> String {
    let mut a = FluentArgs::new();
    a.set("name", c.name.clone());
    a.set("n", c.n);
    t(lang, "wh-session", Some(&a))
}

/// "Came, checked in 18:04", "Didn't come. Justified: exam the next day".
fn how(lang: Lang, c: &Came, gender: Option<&str>) -> String {
    match (c.status.as_deref(), &c.at, &c.reason) {
        (Some("present"), Some(at), _) => {
            of_gender(lang, "pat-came-at", gender, &[("time", at.clone())])
        }
        (Some("present"), None, _) => of_gender(lang, "pat-came", gender, &[]),
        (Some("justified"), _, Some(why)) => of_gender(
            lang,
            "pat-justified-why",
            gender,
            &[("reason", why.clone())],
        ),
        (Some("justified"), ..) => of_gender(lang, "pat-justified", gender, &[]),
        (Some("absent"), ..) => of_gender(lang, "pat-absent", gender, &[]),
        _ => t(lang, "pat-not-marked", None),
    }
}

fn missed(c: &Came) -> bool {
    matches!(c.status.as_deref(), Some("absent" | "justified"))
}

#[component]
pub fn PersonAttendance(
    #[prop(into)] state: Signal<AttendanceState>,
    form: FixForm,
    /// Their first name, and Gender when it is known.
    #[prop(into)]
    first: Signal<String>,
    #[prop(into)] gender: Signal<Option<String>>,
    #[prop(into)] offline: Signal<bool>,
    this_year: i32,
    on_fix: Callback<Fix>,
    on_retry: Callback<()>,
    phone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let event = move |lang: Lang, c: Came| {
        let fixes = c.may && missed(&c) && !offline.get();
        let line_class = if missed(&c) {
            "pat-how pat-missed t-caption"
        } else {
            "pat-how t-caption"
        };
        let inside = view! {
            <span class="pat-text">
                <span class="t-body">{session_name(lang, &c)}</span>
                <span class=line_class>{gender.with(|g| how(lang, &c, g.as_deref()))}</span>
            </span>
            <span class="pat-day t-caption">{day(lang, &c.day, this_year)}</span>
        };
        if fixes {
            view! {
                <li><button type="button" class="pat-event" on:click=move |_| form.start(&c)>{inside}</button></li>
            }
            .into_any()
        } else {
            view! { <li class="pat-event">{inside}</li> }.into_any()
        }
    };
    let year = move |lang: Lang, a: &Attendance| {
        let mut rows = vec![
            ("pat-n-accepted", a.accepted),
            ("pat-n-came", a.came),
            ("pat-n-justified", a.justified),
            ("pat-n-absent", a.absent),
        ];
        // Only where there is room for it (the phone draws four).
        if !phone {
            rows.push(("pat-n-late", a.late));
        }
        let rows = rows
            .into_iter()
            .map(|(k, n)| {
                view! { <ListRow title=t(lang, k, None) end=RowEnd::Value(Signal::stored(n.to_string())) /> }
            })
            .collect_view();
        view! {
            <section class="pat-year">
                {(!phone).then(|| view! { <h2 class="t-title">{t(lang, "pat-year", None)}</h2> })}
                <ListCard>{rows}</ListCard>
            </section>
        }
    };
    let body = move || {
        let lang = ui.lang.get();
        match state.get() {
            Load::Loading => view! {
                <div class="pat-cols" aria-busy="true">
                    <section class="pat-year">{(0..4).map(|_| view! { <SkeletonRow /> }).collect_view()}</section>
                    <section class="pat-events">{(0..5).map(|_| view! { <SkeletonRow /> }).collect_view()}</section>
                </div>
            }
            .into_any(),
            Load::Error(code) => load_error(lang, "pat-error", code, on_retry),
            Load::Ready(a) if a.events.is_empty() => {
                let body = of_gender(
                    lang,
                    "pat-none-body",
                    gender.get().as_deref(),
                    &[("name", first.get())],
                );
                view! {
                    {(!phone).then(|| view! { <h2 class="pat-alone t-title">{t(lang, "pat-year", None)}</h2> })}
                    <StateBlock icon=Icon::Workshop title=t(lang, "pat-none", None) body=body />
                }
                .into_any()
            }
            Load::Ready(a) => {
                let top = year(lang, &a);
                let events = a.events.into_iter().map(|c| event(lang, c)).collect_view();
                view! {
                    <div class="pat-cols">
                        {top}
                        <section class="pat-events">
                            <h3 class="t-label-regular">{t(lang, "pat-events", None)}</h3>
                            <ul>{events}</ul>
                        </section>
                    </div>
                }
                .into_any()
            }
        }
    };
    let title = Signal::derive(move || {
        let lang = ui.lang.get();
        form.of.with(|c| {
            c.as_ref().map_or_else(String::new, |c| {
                format!(
                    "{}{}{}",
                    session_name(lang, c),
                    comma(lang),
                    day(lang, &c.day, this_year)
                )
            })
        })
    });
    let choices = Signal::derive(move || {
        let lang = ui.lang.get();
        let g = gender.get();
        vec![
            ChoiceOption {
                value: "absent".into(),
                label: of_gender(lang, "pat-absent", g.as_deref(), &[]),
            },
            ChoiceOption {
                value: "justified".into(),
                label: t(lang, "pat-is-justified", None),
            },
        ]
    });
    view! {
        <div class="pat" class:pat-phone=phone>
            {phone.then(|| view! { <h1 class="t-title">{move || with(ui.lang.get(), "pat-of", &[("name", first.get())])}</h1> })}
            {body}
        </div>
        <Sheet open=form.open title=title form=true wide=true
            actions=Box::new(move || view! {
                <Button label=tr("notify-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |()| form.open.set(false)) />
                <Button label=tr("plog-save") busy=form.busy disabled=offline
                    on_click=Callback::new(move |()| if let Some(f) = form.written() { on_fix.run(f) }) />
            }.into_any())>
            <div class="choice-bare"><ChoiceGroup label=tr("person-tab-attendance") options=choices value=form.status /></div>
            {move || form.status.with(|s| s == "justified").then(|| view! { <TextField label=tr("pat-why") value=form.why autocomplete="off" /> })}
            {move || form.failed.get().map(|code| view! {
                <p class="form-message form-message-error t-label-regular" role="alert">
                    <IconView icon=Icon::Alert size=18 /><span>{with(ui.lang.get(), "posts-not-saved", &[("code", code)])}</span>
                </p>
            })}
        </Sheet>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn came(status: Option<&str>, at: Option<&str>, reason: Option<&str>) -> Came {
        Came {
            session: "s".into(),
            name: "PCB design".into(),
            n: 1,
            status: status.map(Into::into),
            at: at.map(Into::into),
            reason: reason.map(Into::into),
            ..Came::default()
        }
    }

    #[test]
    fn each_session_says_how_it_went() {
        let say = |c: &Came| how(Lang::En, c, None).replace(['\u{2068}', '\u{2069}'], "");
        assert_eq!(
            say(&came(Some("present"), Some("18:04"), None)),
            "Came, checked in 18:04"
        );
        assert_eq!(say(&came(Some("present"), None, None)), "Came");
        assert_eq!(
            say(&came(Some("justified"), None, Some("exam"))),
            "Didn’t come. Justified: exam"
        );
        assert_eq!(
            say(&came(Some("absent"), None, None)),
            "Didn’t come, no word"
        );
        assert_eq!(
            how(Lang::Fr, &came(Some("present"), None, None), Some("female")),
            "Venue"
        );
    }

    #[test]
    fn a_reason_goes_only_with_a_justified_one() {
        let owner = Owner::new();
        owner.set();
        let f = FixForm::new();
        assert_eq!(f.written(), None);
        f.start(&came(Some("justified"), None, Some(" sick ")));
        assert_eq!(f.written().unwrap().reason.as_deref(), Some("sick"));
        f.status.set("absent".into());
        assert_eq!(f.written().unwrap().reason, None);
    }
}
