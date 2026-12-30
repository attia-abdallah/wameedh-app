//! Badges and stars from Me (P8.01, phone 316:52038 to 52339): the stars and who gave them,
//! the badges, and those still to get. The badges show the same way on the public profile.

use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::badges::{Had, MyBadges};

use crate::app::Ui;
use crate::controls::{IconButton, ListCard, ListRow, RowEnd, Sheet, SkeletonRow, StateBlock};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::badge_words::{BadgeMark, about, from_whom, had_line, name, rule_line};
use crate::screens::certificates_confirm::{with, with_n};
use crate::screens::contacts::{day, offline_line};
use crate::screens::logistics_words::of;
use crate::shared::load::{Load, load_error};

pub type MyBadgesState = Load<MyBadges>;

/// What a badge says when it is pointed at or opened: its words, then the smaller line.
fn says(lang: Lang, b: &Had, ahead: bool, this_year: i32) -> (Option<String>, String) {
    if !ahead {
        return had_line(lang, b, this_year);
    }
    let how = if b.rules.is_empty() {
        about(lang, b.builtin.as_deref(), b.about.as_deref())
    } else {
        Some(rule_line(lang, &b.rules, |_| None))
    };
    (how, String::new())
}

/// The marks with their names. On PC a badge says its words when pointed at or reached by
/// keyboard (316:60851); on a phone it opens in a sheet (316:52102).
#[component]
pub fn BadgeGrid(
    badges: Vec<Had>,
    this_year: i32,
    phone: bool,
    /// Still to get.
    #[prop(optional)]
    ahead: bool,
    on_open: Callback<(Had, bool)>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tiles = move || {
        let lang = ui.lang.get();
        badges
            .iter()
            .cloned()
            .map(|b| {
                let title = name(lang, b.builtin.as_deref(), &b.name);
                let mark = view! { <BadgeMark icon=b.icon.clone() picture=Signal::stored(b.picture.clone()) ahead=ahead /> };
                let named = view! { <span class="bdg-tile-name t-label-regular" dir="auto">{title}</span> };
                if phone {
                    view! {
                        <li>
                            <button type="button" class="bdg-tile" class:bdg-tile-ahead=ahead
                                on:click=move |_| on_open.run((b.clone(), ahead))>{mark}{named}</button>
                        </li>
                    }
                    .into_any()
                } else {
                    let (words, small) = says(lang, &b, ahead, this_year);
                    view! {
                        <li class="bdg-tile bdg-tile-pc" class:bdg-tile-ahead=ahead tabindex="0">
                            {mark}{named}
                            <span class="bdg-card">
                                {words.map(|w| view! { <span class="t-body" dir="auto">{w}</span> })}
                                {(!small.is_empty()).then(|| view! { <span class="t-caption">{small}</span> })}
                            </span>
                        </li>
                    }
                    .into_any()
                }
            })
            .collect_view()
    };
    view! { <ul class="bdg-tiles">{tiles}</ul> }
}

/// A badge open on a phone.
#[component]
pub fn BadgeSheet(
    open: RwSignal<bool>,
    #[prop(into)] shown: Signal<Option<(Had, bool)>>,
    this_year: i32,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let title = Signal::derive(move || {
        let lang = ui.lang.get();
        shown.with(|s| {
            s.as_ref()
                .map(|(b, _)| name(lang, b.builtin.as_deref(), &b.name))
                .unwrap_or_default()
        })
    });
    let inside = move || {
        let lang = ui.lang.get();
        let (b, ahead) = shown.get()?;
        let (words, small) = says(lang, &b, ahead, this_year);
        let people = b.people.filter(|n| *n > 0 && !ahead);
        Some(view! {
            <div class="bdg-tile" class:bdg-tile-ahead=ahead>
                <BadgeMark icon=b.icon.clone() picture=Signal::stored(b.picture.clone()) ahead=ahead size=72 />
                <span class="bdg-tile-name t-label-regular" dir="auto">{title.get_untracked()}</span>
            </div>
            {words.map(|w| view! { <p class="bdg-says t-body" dir="auto">{w}</p> })}
            {(!small.is_empty()).then(|| view! { <p class="bdg-small t-caption">{small}</p> })}
            {people.map(|n| view! { <p class="bdg-small t-caption">{with_n(lang, "bdg-have-n", n as usize)}</p> })}
        })
    };
    view! { <Sheet open=open title=title>{inside}</Sheet> }
}

/// "2, from Abdallah and Imane".
fn stars_line(lang: Lang, all: &MyBadges) -> String {
    let n: u32 = all.stars.iter().map(|s| s.count).sum();
    let by: Vec<String> = all.stars.iter().filter_map(|s| s.by.clone()).collect();
    match from_whom(lang, &by) {
        Some(who) => with(
            lang,
            "bdg-stars-from",
            &[("n", n.to_string()), ("who", who)],
        ),
        None => n.to_string(),
    }
}

#[component]
pub fn MyBadgesPage(
    #[prop(into)] state: Signal<MyBadgesState>,
    /// The badge open on a phone, and whether it is still to get.
    shown: RwSignal<Option<(Had, bool)>>,
    #[prop(into)] offline: Signal<bool>,
    #[prop(into)] loaded_at: Signal<Option<String>>,
    this_year: i32,
    phone: bool,
    on_back: Callback<()>,
    on_retry: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let badge_open = RwSignal::new(shown.with_untracked(Option::is_some));
    let stars_open = RwSignal::new(false);
    let open = Callback::new(move |x: (Had, bool)| {
        shown.set(Some(x));
        badge_open.set(true);
    });
    let body = move || {
        let lang = ui.lang.get();
        let all = match state.get() {
            Load::Loading => {
                return view! { <div aria-busy="true">{(0..4).map(|_| view! { <SkeletonRow /> }).collect_view()}</div> }.into_any();
            }
            Load::Error(code) => return load_error(lang, "bdg-error", code, on_retry),
            Load::Ready(all) => all,
        };
        let stars = (!all.stars.is_empty()).then(|| {
            let line = stars_line(lang, &all);
            view! {
                <ListCard>
                    <ListRow title=tr("bdg-stars") caption=line end=RowEnd::Chevron
                        on_click=Callback::new(move |()| stars_open.set(true)) />
                </ListCard>
            }
        });
        let grid = |badges: Vec<Had>, ahead: bool| view! { <BadgeGrid badges=badges this_year=this_year phone=phone ahead=ahead on_open=open /> };
        let has = !all.badges.is_empty();
        let yours = has.then(|| {
            let n = all.badges.len();
            view! {
                <section class="bdg-part">
                    <h2 class="t-label">{with_n(lang, "bdg-yours", n)}</h2>
                    {grid(all.badges.clone(), false)}
                </section>
            }
        });
        let none = (!has).then(|| view! { <StateBlock icon=Icon::Bulb title=tr("bdg-none") body=tr("bdg-none-body") /> });
        let get = (!all.get.is_empty()).then(|| {
            view! {
                <section class="bdg-part">
                    <h2 class="t-label">{tr("bdg-get")}</h2>
                    {grid(all.get.clone(), true)}
                </section>
            }
        });
        view! { {stars}{yours}{none}{get} }.into_any()
    };
    let stars_list = move || {
        let lang = ui.lang.get();
        let Load::Ready(all) = state.get() else {
            return None;
        };
        let rows = all
            .stars
            .iter()
            .flat_map(|s| std::iter::repeat_n(s.clone(), s.count as usize))
            .map(|s| {
                let on = day(lang, &s.day, this_year);
                let line = match &s.by {
                    Some(by) => with(lang, "bdg-from-by", &[("day", on), ("by", of(lang, by))]),
                    None => on,
                };
                view! { <li class="pp-star t-body"><IconView icon=Icon::Star size=20 /><span>{line}</span></li> }
            })
            .collect_view();
        Some(view! { <ul class="pp-stars">{rows}</ul> })
    };
    let offline_note = move || {
        (offline.get() && state.with(|s| matches!(s, Load::Ready(_))))
            .then(|| offline_line(ui.lang.get(), loaded_at.get()))
    };
    let sheets = view! {
        <BadgeSheet open=badge_open shown=shown this_year=this_year />
        <Sheet open=stars_open title=tr("bdg-stars")>{stars_list}</Sheet>
    };
    let nav = view! { <IconButton icon=Icon::Back label=tr("go-back") on_click=on_back /> };
    if phone {
        view! {
            <div class="ct ct-phone bdg">
                <div class="auth-nav give-nav ct-nav">{nav}</div>
                <div class="ct-page">
                    <h1 class="t-large-title">{tr("bdg-title")}</h1>
                    {offline_note}
                    {body}
                </div>
            </div>
            {sheets}
        }
        .into_any()
    } else {
        view! {
            <div class="bdg bdg-pc bdg-mine pc-page">
                <nav class="auth-nav give-nav">{nav}</nav>
                <h1 class="t-large-title">{tr("bdg-title")}</h1>
                {offline_note}
                {body}
            </div>
            {sheets}
        }
        .into_any()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wameedh_supa::badges::{Given, Rule};

    #[test]
    fn stars_are_counted_with_who_gave_them() {
        let star = |by: &str| Given {
            count: 1,
            day: "2026-12-01".into(),
            by: Some(by.into()),
        };
        let all = MyBadges {
            stars: vec![star("Abdallah Attia"), star("Imane Rahmani")],
            ..MyBadges::default()
        };
        let line = stars_line(Lang::En, &all).replace(['\u{2068}', '\u{2069}'], "");
        assert_eq!(line, "2, from Abdallah and Imane");
        let alone = MyBadges {
            stars: vec![Given {
                count: 1,
                ..Given::default()
            }],
            ..MyBadges::default()
        };
        assert_eq!(stars_line(Lang::En, &alone), "1");
    }

    #[test]
    fn one_still_to_get_says_how() {
        let b = Had {
            name: "Regular".into(),
            about: Some("Never misses one.".into()),
            rules: vec![Rule {
                times: 10,
                year: true,
                ..Rule::default()
            }],
            ..Had::default()
        };
        let (words, small) = says(Lang::En, &b, true, 2026);
        assert_eq!(
            words.unwrap().replace(['\u{2068}', '\u{2069}'], ""),
            "10 check-ins in a year"
        );
        assert!(small.is_empty());
    }
}
