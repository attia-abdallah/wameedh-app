//! P0.49 Give a star, inside the Person page's Points and stars tab (PC, 242:112581):
//! Points (only admins see these: the total, then QR check-ins, tickets done and
//! volunteering) and Stars (Give stars, each giving with how many, who and when, More to
//! take it back), two 460 columns 32 apart. Give stars (242:112985), stars given
//! (242:113063), take stars back (242:113496).
//! abdallah, 16 Dec: give 1 to 10 at once; what they were for is for the log only, not
//! shown here or on the public profile (which shows how many, R151).

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::date::Day;
use wameedh_supa::stars::{PersonStars, Star};

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, IconButton, Sheet, SkeletonRow, StateBlock, TextField};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::past_years::YearMessage;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StarsState {
    Loading,
    Error(String),
    Ready(PersonStars),
}

fn first_name(full: &str) -> String {
    full.split_whitespace()
        .next()
        .unwrap_or_default()
        .to_string()
}

/// The tab's body.
#[component]
pub fn PointsAndStars(
    #[prop(into)] state: Signal<StarsState>,
    #[prop(into)] message: Signal<Option<YearMessage>>,
    /// The person's full name.
    #[prop(into)]
    name: Signal<String>,
    on_give: Callback<()>,
    /// Take back: (giving id, how many stars).
    on_take_back: Callback<(String, u32)>,
    on_retry: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let body = move || {
        let lang = ui.lang.get();
        match state.get() {
            StarsState::Loading => view! {
                <section class="person-column">{(0..3).map(|_| view! { <SkeletonRow /> }).collect_view()}</section>
            }
            .into_any(),
            StarsState::Error(code) => {
                let mut a = FluentArgs::new();
                a.set("code", code);
                view! {
                    <StateBlock icon=Icon::Alert title=t(lang, "stars-error", None)
                        body=t(lang, "server-error", Some(&a))
                        action=Box::new(move || view! {
                            <Button label=tr("me-retry") kind=ButtonKind::Secondary on_click=on_retry />
                        }.into_any()) />
                }
                .into_any()
            }
            StarsState::Ready(s) => {
                let points = s.points.map(|p| {
                    let row = |key: &'static str, n: u32, pts: u32| {
                        let mut a = FluentArgs::new();
                        a.set("n", n);
                        view! {
                            <div class="stars-point t-body">
                                <span>{t(lang, key, Some(&a))}</span>
                                <span class="stars-point-n">{pts.to_string()}</span>
                            </div>
                        }
                    };
                    view! {
                        <section class="stars-col">
                            <header class="stars-head">
                                <h2 class="t-headline">{t(lang, "stars-points", None)}</h2>
                                <span class="stars-only t-caption">
                                    <IconView icon=Icon::Lock size=16 />{t(lang, "stars-only-admins", None)}
                                </span>
                            </header>
                            <p class="t-display stars-total">{p.total().to_string()}</p>
                            <div class="stars-points">
                                {row("stars-checkins", p.checkins, p.checkin_points)}
                                {row("stars-tickets", p.tickets, p.ticket_points)}
                                {row("stars-volunteering", p.volunteering, p.volunteering_points)}
                            </div>
                        </section>
                    }
                });
                let gives = s.gives;
                let stars = s.stars.map(|list| {
                    let rows = list
                        .into_iter()
                        .map(|st: Star| {
                            let day = Day::parse(&st.at)
                                .map(|d| d.format_with_weekday(lang))
                                .unwrap_or(st.at.clone());
                            let caption = match &st.by {
                                Some(by) => format!("{by}{} {day}", if lang == wameedh_core::Lang::Ar { "،" } else { "," }),
                                None => day,
                            };
                            let mut a = FluentArgs::new();
                            a.set("n", st.count);
                            let how_many = t(lang, "stars-count", Some(&a));
                            a.set("when", caption.clone());
                            let more = t(lang, "stars-more", Some(&a));
                            let (id, count) = (st.id.clone(), st.count);
                            view! {
                                <li class="stars-star">
                                    <IconView icon=Icon::Star size=20 />
                                    <span class="stars-star-text">
                                        <span class="t-body">{how_many}</span>
                                        <span class="t-caption stars-star-by">{caption}</span>
                                    </span>
                                    {gives.then(|| view! {
                                        <IconButton icon=Icon::More label=more
                                            on_click=Callback::new(move |_| on_take_back.run((id.clone(), count))) />
                                    })}
                                </li>
                            }
                        })
                        .collect_view();
                    let mut a = FluentArgs::new();
                    a.set("first", first_name(&name.get()));
                    view! {
                        <section class="stars-col">
                            <header class="stars-head">
                                <h2 class="t-headline">{t(lang, "stars-stars", None)}</h2>
                                {gives.then(|| view! {
                                    <Button label=tr("person-give-star") kind=ButtonKind::Secondary on_click=on_give />
                                })}
                            </header>
                            <ul class="stars-list">{rows}</ul>
                            <p class="t-caption stars-note">{t(lang, "stars-note", Some(&a))}</p>
                        </section>
                    }
                });
                view! { <div class="stars-cols">{points}{stars}</div> }.into_any()
            }
        }
    };
    view! {
        <div class="stars-tab">
            {move || message.get().map(|m| view! {
                <p class="form-message t-label-regular" class:form-message-success=m.ok
                    class:form-message-error=!m.ok role=if m.ok { "status" } else { "alert" }>
                    <IconView icon=if m.ok { Icon::Check } else { Icon::Alert } size=18 />
                    <span>{m.text.clone()}</span>
                </p>
            })}
            {body}
        </div>
    }
}

/// The most stars one giving carries.
pub const MOST_STARS: u32 = 10;

/// Give stars (242:112985): how many (1 to 10), what it's for (the log only), then Give.
#[component]
pub fn GiveStarSheet(
    open: RwSignal<bool>,
    #[prop(into)] name: Signal<String>,
    #[prop(into)] busy: Signal<bool>,
    /// (what it's for, how many).
    on_give: Callback<(String, u32)>,
    #[prop(optional)] start: Option<(&'static str, u32)>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let reason = RwSignal::new(start.map(|s| s.0).unwrap_or_default().to_string());
    let count = RwSignal::new(start.map_or(1, |s| s.1));
    let tried = RwSignal::new(false);
    Effect::new(move |_| {
        if open.get() && start.is_none() {
            reason.set(String::new());
            count.set(1);
            tried.set(false);
        }
    });
    let error = Signal::derive(move || {
        (tried.get() && reason.with(|r| r.trim().is_empty()))
            .then(|| t(ui.lang.get(), "stars-reason-missing", None))
    });
    let title = Signal::derive(move || {
        let mut a = FluentArgs::new();
        a.set("name", name.get());
        t(ui.lang.get(), "stars-give-title", Some(&a))
    });
    let give_label = Signal::derive(move || {
        let mut a = FluentArgs::new();
        a.set("n", count.get());
        t(ui.lang.get(), "stars-give", Some(&a))
    });
    let give = Callback::new(move |_| {
        tried.set(true);
        let r = reason.get_untracked().trim().to_string();
        if !r.is_empty() {
            on_give.run((r, count.get_untracked()));
        }
    });
    let id = "stars-how-many";
    view! {
        <Sheet open=open title=title form=true wide=true
            actions=Box::new(move || view! {
                <Button label=tr("notify-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |_| open.set(false)) />
                <Button label=give_label busy=busy on_click=give />
            }.into_any())>
            <div class="stars-how-many" role="group" aria-labelledby=id>
                <span class="t-label stars-how-label" id=id>{tr("stars-how-many")}</span>
                <div class="stars-stepper">
                    <Button label=Signal::stored("−".to_string()) kind=ButtonKind::Secondary
                        disabled=Signal::derive(move || count.get() <= 1)
                        on_click=Callback::new(move |_| count.update(|c| *c = (*c).saturating_sub(1).max(1))) />
                    <output class="stars-count t-title" aria-live="polite">{move || count.get().to_string()}</output>
                    <Button label=Signal::stored("+".to_string()) kind=ButtonKind::Secondary
                        disabled=Signal::derive(move || count.get() >= MOST_STARS)
                        on_click=Callback::new(move |_| count.update(|c| *c = (*c + 1).min(MOST_STARS))) />
                </div>
            </div>
            <TextField label=tr("stars-reason") value=reason error=error helper=tr("stars-reason-log")
                autocomplete="off" />
        </Sheet>
    }
}

/// Take stars back (242:113496): the whole giving.
#[component]
pub fn TakeBackSheet(
    open: RwSignal<bool>,
    #[prop(into)] name: Signal<String>,
    /// How many stars the giving carries.
    #[prop(into)]
    count: Signal<u32>,
    #[prop(into)] busy: Signal<bool>,
    on_take_back: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let args = move || {
        let mut a = FluentArgs::new();
        a.set("first", first_name(&name.get()));
        a.set("n", count.get());
        a
    };
    let title = Signal::derive(move || t(ui.lang.get(), "stars-take-back-title", Some(&args())));
    let body = Signal::derive(move || t(ui.lang.get(), "stars-take-back-body", Some(&args())));
    view! {
        <Sheet open=open title=title form=true wide=true
            actions=Box::new(move || view! {
                <Button label=tr("notify-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |_| open.set(false)) />
                <Button label=tr("stars-take-back") kind=ButtonKind::Destructive busy=busy on_click=on_take_back />
            }.into_any())>
            <p class="t-body stars-take">{body}</p>
        </Sheet>
    }
}
