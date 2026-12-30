//! P0.32 Give a title (PC 134:19832 to 134:21745, phone 455:1366 to 455:2807): five
//! steps, Person, Titles, Powers, Where, Review, then giving, error and done.
//!
//! Several titles can be ticked at once (R73); each comes with its own powers, ticked in
//! step 3 (abdallah, 16 Dec): untick any this person shouldn't have (a cut, for them
//! only), tick others on top (extra, for them only).
//! Edit without view is allowed (7 Dec). Where: the whole club, or one workshop or
//! event once workshops exist (phase 1). Until: the end of this mandate (the Handover,
//! P0.48, takes it away) or no end. Only the app admin, or someone they delegated
//! (P0.35), reaches this screen; the database checks it again.

use std::collections::BTreeMap;

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::people::{Catalogue, GivableTitle, GivePlace, GivenPower, Lasts, Person};

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, Checkbox, IconButton, ListCard, ListRow, RowEnd, Select, SelectOption,
    SkeletonRow, StateBlock, TextField,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::people::{person_line, title_name};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GiveState {
    Idle,
    Giving,
    Failed(String),
    Done,
}

/// What step 5 sends.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GiveRequest {
    pub person: String,
    pub titles: Vec<String>,
    pub extras: Vec<GivenPower>,
    /// Parts of the titles' powers unticked: `view`/`edit` true is the part taken off.
    pub cuts: Vec<GivenPower>,
    /// The one workshop it is for; none is the whole club.
    pub event: Option<String>,
    pub lasts: Lasts,
}

/// The titles still to give: not held already, and mine to give.
fn offered<'a>(titles: &'a [GivableTitle], held: &[String]) -> Vec<&'a GivableTitle> {
    titles
        .iter()
        .filter(|t| t.allowed && !held.contains(&t.name))
        .collect()
}

/// The powers the ticked titles come with, each power once, view and edit joined.
fn defaults(titles: &[GivableTitle], ticked: &[String]) -> BTreeMap<String, (bool, bool)> {
    let mut m = BTreeMap::new();
    for t in titles.iter().filter(|t| ticked.contains(&t.id)) {
        for p in &t.powers {
            let e = m.entry(p.key.clone()).or_insert((false, false));
            e.0 |= p.view;
            e.1 |= p.edit;
        }
    }
    m
}

/// "2026–2027": the mandate runs with the university year, September to August.
pub fn mandate_years(year: i32, month: u32) -> String {
    let start = if month >= 9 { year } else { year - 1 };
    format!("{start}\u{2013}{}", start + 1)
}

/// Between the parts of a person's line.
const SEP: &str = ". ";

fn first_name(full: &str) -> String {
    crate::shared::names::first_name(full).to_string()
}

#[component]
pub fn GiveTitle(
    #[prop(into)] people: Signal<Option<Vec<Person>>>,
    /// None while loading; the titles I may give.
    #[prop(into)]
    titles: Signal<Option<Vec<GivableTitle>>>,
    #[prop(into)] catalogue: Signal<Catalogue>,
    /// The workshops a title can be given for.
    #[prop(into)]
    places: Signal<Vec<GivePlace>>,
    /// Opened from a person (People, Person): step 2 with them picked.
    #[prop(optional)]
    start_person: Option<String>,
    /// Today's year and month, for the mandate's name.
    today: (i32, u32),
    state: RwSignal<GiveState>,
    phone: bool,
    on_give: Callback<GiveRequest>,
    on_cancel: Callback<()>,
    on_open_profile: Callback<String>,
    /// Starts the preview on a step (debug page only).
    #[prop(optional)]
    start_step: Option<u8>,
    #[prop(optional)] start_ticked: Option<Vec<String>>,
    /// The workshop already chosen (debug page only).
    #[prop(optional)]
    start_place: Option<String>,
    /// The catalogue didn't load: its error code, for step 3.
    #[prop(optional, into)]
    catalogue_error: Option<Signal<Option<String>>>,
    /// Step 3's Try again, when the catalogue didn't load.
    #[prop(optional)]
    on_retry_catalogue: Option<Callback<()>>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let step = RwSignal::new(start_step.unwrap_or(if start_person.is_some() { 2 } else { 1 }));
    let picked = RwSignal::new(start_person);
    let query = RwSignal::new(String::new());
    let ticked = RwSignal::new(start_ticked.unwrap_or_default());
    // Extra ticks, on top of the titles' own: key -> (view, edit).
    let extras = RwSignal::new(BTreeMap::<String, (bool, bool)>::new());
    // The titles' own powers unticked: key -> (view taken off, edit taken off).
    let cuts = RwSignal::new(BTreeMap::<String, (bool, bool)>::new());
    let until = RwSignal::new("mandate".to_string());
    let mandate = mandate_years(today.0, today.1);
    // For one workshop: which, and whether it ends with it.
    let in_one = RwSignal::new(start_place.as_ref().is_some_and(|p| !p.is_empty()));
    let place = RwSignal::new(start_place.unwrap_or_default());
    let place_until = RwSignal::new("event".to_string());

    let person = Memo::new(move |_| {
        let id = picked.get()?;
        people.get()?.into_iter().find(|p| p.id == id)
    });
    let all_titles = Memo::new(move |_| titles.get().unwrap_or_default());
    let held = Memo::new(move |_| {
        person
            .get()
            .map(|p| p.titles.iter().map(|t| t.name.clone()).collect::<Vec<_>>())
            .unwrap_or_default()
    });
    let defaults_now = Memo::new(move |_| defaults(&all_titles.get(), &ticked.get()));
    let ticked_names = move |lang: Lang| {
        all_titles
            .get()
            .iter()
            .filter(|t| ticked.get().contains(&t.id))
            .map(|t| title_name(lang, t.builtin.as_deref(), &t.name))
            .collect::<Vec<_>>()
    };
    // Every power given: the titles' own less the cuts, joined with the extras.
    let given = Memo::new(move |_| {
        let mut m = defaults_now.get();
        for (k, (cv, ce)) in cuts.get() {
            if let Some(x) = m.get_mut(&k) {
                x.0 &= !cv;
                x.1 &= !ce;
            }
        }
        for (k, (v, e)) in extras.get() {
            let x = m.entry(k).or_insert((false, false));
            x.0 |= v;
            x.1 |= e;
        }
        m.retain(|_, (v, e)| *v || *e);
        m
    });

    // Only what can be given for one workshop counts there.
    let per_event =
        move |k: &str| catalogue.with(|c| c.powers.iter().any(|p| p.key == k && p.per_event));
    let one_offered = Memo::new(move |_| {
        places.with(|l| !l.is_empty())
            && (!ticked.with(Vec::is_empty) || given.get().keys().any(|k| per_event(k)))
    });
    let one = Memo::new(move |_| in_one.get() && one_offered.get());
    let place_name = Memo::new(move |_| {
        places.with(|l| {
            l.iter()
                .find(|w| w.id == place.get())
                .map(|w| w.name.clone())
        })
    });

    let heading = move || {
        let lang = ui.lang.get();
        let Some(p) = person.get() else {
            return t(lang, "give-title", None);
        };
        let names = ticked_names(lang);
        let mut a = FluentArgs::new();
        a.set("name", p.full_name.clone());
        a.set("first", first_name(&p.full_name));
        a.set("n", names.len());
        a.set("title", names.first().cloned().unwrap_or_default());
        let key = match (state.get() == GiveState::Done, names.len()) {
            (true, 1) => "give-title-done-one",
            (true, _) => "give-title-done-many",
            (false, 0) => "give-title-to",
            (false, 1) => "give-title-the",
            (false, _) => "give-title-many",
        };
        t(lang, key, Some(&a))
    };

    let steps = move || {
        let lang = ui.lang.get();
        let now = step.get();
        (1u8..=5)
            .map(|n| {
                let key = [
                    "",
                    "give-step-person",
                    "give-step-titles",
                    "give-step-powers",
                    "give-step-where",
                    "give-step-review",
                ][n as usize];
                let on = n == now;
                let label = (on || !phone).then(|| t(lang, key, None));
                let reachable =
                    n < now && state.get() != GiveState::Giving && state.get() != GiveState::Done;
                view! {
                    <button type="button" class="give-step t-label-regular" class:give-step-on=on
                        aria-current=on.then_some("step") disabled=!reachable
                        on:click=move |_| step.set(n)>
                        <span class="give-step-n">{n.to_string()}</span>
                        {label.map(|l| view! { <span>{l}</span> })}
                    </button>
                }
            })
            .collect_view()
    };

    // Step 1: who.
    let step_person = move || {
        let lang = ui.lang.get();
        let q = query.get().trim().to_lowercase();
        let list = people.get();
        let results: Vec<Person> = match &list {
            Some(all) if !q.is_empty() => all
                .iter()
                .filter(|p| {
                    p.full_name.to_lowercase().contains(&q)
                        || p.username
                            .as_deref()
                            .is_some_and(|u| u.to_lowercase().contains(q.trim_start_matches('@')))
                        || p.email
                            .as_deref()
                            .is_some_and(|e| e.to_lowercase().contains(&q))
                        || p.student_id.as_deref().is_some_and(|s| s.contains(&q))
                })
                .take(5)
                .cloned()
                .collect(),
            _ => person.get().into_iter().collect(),
        };
        let cards = results
            .into_iter()
            .map(|p| {
                let id = p.id.clone();
                let id2 = p.id.clone();
                let mut line = person_line(lang, &p, false);
                // Figma: "@amina.bk. L3, group 2. Media team": the first title instead of the date.
                if let Some(pos) = line.rfind(SEP) {
                    line.truncate(pos);
                }
                if let Some(tl) = p
                    .titles
                    .iter()
                    .find(|t| t.builtin.as_deref() != Some("member"))
                {
                    line.push_str(SEP);
                    line.push_str(&title_name(lang, tl.builtin.as_deref(), &tl.name));
                }
                view! {
                    <button type="button" class="give-person"
                        class:give-person-on=move || picked.get().as_deref() == Some(id.as_str())
                        on:click=move |_| picked.set(Some(id2.clone()))>
                        <span class="t-body">{p.full_name.clone()}</span>
                        <span class="give-person-line t-label-regular">{line}</span>
                    </button>
                }
            })
            .collect_view();
        view! {
            <TextField label=tr("give-who") value=query helper=tr("give-who-helper") autocomplete="off" />
            {list.is_none().then(|| view! { <SkeletonRow /> })}
            <div class="give-people">{cards}</div>
        }
    };

    // Step 2: titles.
    let step_titles = move || {
        let lang = ui.lang.get();
        let Some(p) = person.get() else {
            return ().into_any();
        };
        let has: Vec<String> = p
            .titles
            .iter()
            .map(|h| title_name(lang, h.builtin.as_deref(), &h.name))
            .collect();
        let mut a = FluentArgs::new();
        a.set("first", first_name(&p.full_name));
        a.set("titles", has.join(", "));
        let lead = if has.is_empty() {
            t(lang, "give-titles-lead-none", None)
        } else {
            t(lang, "give-titles-lead", Some(&a))
        };
        let titles_now = all_titles.get();
        let rows = match titles.get() {
            None => (0..4).map(|_| view! { <SkeletonRow /> }).collect_view().into_any(),
            Some(_) => offered(&titles_now, &held.get())
                .into_iter()
                .map(|tl| {
                    let id = tl.id.clone();
                    let on = RwSignal::new(ticked.get_untracked().contains(&id));
                    Effect::new(move |_| {
                        let v = on.get();
                        let id = id.clone();
                        ticked.update(|list| {
                            list.retain(|x| *x != id);
                            if v {
                                list.push(id);
                            }
                        });
                    });
                    let name = title_name(lang, tl.builtin.as_deref(), &tl.name);
                    let line = tl
                        .builtin
                        .as_deref()
                        .map(|b| format!("title-line-{}", b.replace('_', "-")))
                        .map(|k| (t(lang, &k, None), k))
                        .filter(|(s, k)| s != k)
                        .map(|(s, _)| s);
                    view! {
                        <div class="give-title-row">
                            <Checkbox checked=on label=Signal::stored(name.clone()) />
                            <span class="give-title-text">
                                <span class="t-body">{name}</span>
                                {line.map(|l| view! { <span class="give-title-line t-label-regular">{l}</span> })}
                            </span>
                        </div>
                    }
                })
                .collect_view()
                .into_any(),
        };
        view! {
            <p class="give-lead t-body">{lead}</p>
            <div class="give-card">{rows}</div>
        }
        .into_any()
    };

    // Step 3: powers.
    let step_powers = move || {
        let lang = ui.lang.get();
        let Some(p) = person.get() else {
            return ().into_any();
        };
        let names = ticked_names(lang);
        let mut a = FluentArgs::new();
        a.set("first", first_name(&p.full_name));
        a.set("title", names.first().cloned().unwrap_or_default());
        let lead = match names.len() {
            0 => t(lang, "give-powers-lead-none", Some(&a)),
            1 => t(lang, "give-powers-lead", Some(&a)),
            _ => t(lang, "give-powers-lead-many", Some(&a)),
        };
        let cat = catalogue.get();
        if cat.powers.is_empty() {
            if let Some(code) = catalogue_error.and_then(|e| e.get()) {
                let mut a = FluentArgs::new();
                a.set("code", code);
                let retry = on_retry_catalogue.unwrap_or(Callback::new(|_| ()));
                return view! {
                    <StateBlock icon=Icon::Alert title=t(lang, "powers-error", None)
                        body=t(lang, "server-error", Some(&a))
                        action=Box::new(move || view! {
                            <Button label=tr("me-retry") kind=ButtonKind::Secondary on_click=retry />
                        }.into_any()) />
                }
                .into_any();
            }
            // The catalogue is still on its way.
            return view! {
                <p class="give-lead t-body">{lead}</p>
                {(0..4).map(|_| view! { <SkeletonRow /> }).collect_view()}
            }
            .into_any();
        }
        let base = defaults_now.get();
        let groups = cat
            .grouped()
            .into_iter()
            .map(|(g, powers)| {
                let ticks = StoredValue::new(Vec::<(RwSignal<bool>, RwSignal<bool>)>::new());
                let rows = powers
                    .into_iter()
                    .map(|pw| {
                        let key = pw.key.clone();
                        let (dv, de) = base.get(&key).copied().unwrap_or((false, false));
                        let (xv, xe) = extras.get_untracked().get(&key).copied().unwrap_or((false, false));
                        let (cv, ce) = cuts.get_untracked().get(&key).copied().unwrap_or((false, false));
                        let v = RwSignal::new((dv && !cv) || xv);
                        let e = RwSignal::new((de && !ce) || xe);
                        ticks.update_value(|l| l.push((v, e)));
                        let k2 = key.clone();
                        Effect::new(move |_| {
                            let (vv, ee) = (v.get(), e.get());
                            let set = |m: &mut BTreeMap<String, (bool, bool)>, x: (bool, bool)| {
                                if x == (false, false) {
                                    m.remove(&k2);
                                } else {
                                    m.insert(k2.clone(), x);
                                }
                            };
                            extras.update(|m| set(m, (vv && !dv, ee && !de)));
                            cuts.update(|m| set(m, (dv && !vv, de && !ee)));
                        });
                        let name = pw.name.pick(lang.tag()).to_string();
                        let mut av = FluentArgs::new();
                        av.set("power", name.clone());
                        view! {
                            <div class="give-power" role="row">
                                <span class="t-label" role="cell">{name}</span>
                                <span role="cell"><Checkbox checked=v label=Signal::stored(t(lang, "give-view-of", Some(&av))) /></span>
                                <span role="cell"><Checkbox checked=e label=Signal::stored(t(lang, "give-edit-of", Some(&av))) /></span>
                            </div>
                        }
                    })
                    .collect_view();
                // A section in one press (abdallah, 24 Dec): every View and Edit, or none.
                let every = Memo::new(move |_| ticks.with_value(|l| l.iter().all(|(v, e)| v.get() && e.get())));
                let all_label = Signal::derive(move || {
                    let key = if every.get() { "give-clear-all" } else { "give-select-all" };
                    t(lang, key, None)
                });
                let press = move |_| {
                    let to = !every.get_untracked();
                    ticks.with_value(|l| {
                        for (v, e) in l {
                            v.set(to);
                            e.set(to);
                        }
                    });
                };
                view! {
                    <section class="give-group">
                        <div class="give-group-head">
                            <h2 class="give-group-name t-headline">{g.name.pick(lang.tag()).to_string()}</h2>
                            <button type="button" class="section-action t-label" on:click=press>{all_label}</button>
                        </div>
                        <div class="give-powers" role="table">
                            <div class="give-power give-power-head t-caption" role="row">
                                <span role="columnheader">{t(lang, "person-col-power", None)}</span>
                                <span role="columnheader">{t(lang, "people-power-view", None)}</span>
                                <span role="columnheader">{t(lang, "people-power-edit", None)}</span>
                            </div>
                            {rows}
                        </div>
                    </section>
                }
            })
            .collect_view();
        view! {
            <p class="give-lead t-body">{lead}</p>
            {groups}
        }
        .into_any()
    };

    // Step 4: where and until.
    let mandate2 = mandate.clone();
    let until_options = Signal::derive(move || {
        let lang = ui.lang.get();
        let mut a = FluentArgs::new();
        a.set("years", mandate2.clone());
        vec![
            SelectOption {
                value: "mandate".into(),
                label: t(lang, "give-until-mandate", Some(&a)),
            },
            SelectOption {
                value: "always".into(),
                label: t(lang, "give-until-always", None),
            },
        ]
    });
    let place_options = Signal::derive(move || {
        places.with(|l| {
            l.iter()
                .map(|w| SelectOption {
                    value: w.id.clone(),
                    label: w.name.clone(),
                })
                .collect::<Vec<_>>()
        })
    });
    let place_until_options = Signal::derive(move || {
        let lang = ui.lang.get();
        let mut a = FluentArgs::new();
        a.set("name", place_name.get().unwrap_or_default());
        vec![
            SelectOption {
                value: "event".into(),
                label: t(lang, "give-until-place", Some(&a)),
            },
            SelectOption {
                value: "always".into(),
                label: t(lang, "give-until-always", None),
            },
        ]
    });
    let choice = move |to_one: bool, key: &'static str| {
        view! {
            <button type="button" role="radio" class="choice-option t-label"
                aria-checked=move || (one.get() == to_one).to_string()
                class:choice-chosen=move || one.get() == to_one
                on:click=move |_| in_one.set(to_one)>
                {tr(key)}
            </button>
        }
    };
    let step_where = move || {
        view! {
            <p class="give-lead t-body">{tr("give-where-lead")}</p>
            <div class="give-where" role="radiogroup" aria-label=tr("give-step-where")>
                {choice(false, "give-where-club")}
                <Show when=move || one_offered.get()>{choice(true, "give-where-one")}</Show>
            </div>
            <Show when=move || one.get()
                fallback=move || view! { <Select label=tr("give-until") options=until_options value=until /> }>
                <Select label=tr("give-place") options=place_options value=place />
                <Show when=move || place_name.with(Option::is_some)>
                    <Select label=tr("give-until") options=place_until_options value=place_until />
                </Show>
            </Show>
        }
    };

    // Step 5: review.
    let mandate3 = mandate.clone();
    let step_review = move || {
        let lang = ui.lang.get();
        let Some(p) = person.get() else {
            return ().into_any();
        };
        let names = ticked_names(lang);
        let mut a = FluentArgs::new();
        a.set("years", mandate3.clone());
        a.set("name", place_name.get().unwrap_or_default());
        let only_there = one.get();
        let place = if only_there && place_until.get() == "always" {
            t(lang, "give-where-place-always", Some(&a))
        } else if only_there {
            t(lang, "give-where-place", Some(&a))
        } else if until.get() == "always" {
            t(lang, "give-where-club-always", None)
        } else {
            t(lang, "give-where-club-mandate", Some(&a))
        };
        let cat = catalogue.get();
        let mut in_order: Vec<(String, (bool, bool))> = given
            .get()
            .into_iter()
            .filter(|(k, _)| !only_there || per_event(k))
            .collect();
        let sort_of = |k: &str| {
            cat.powers
                .iter()
                .find(|x| x.key == k)
                .map(|x| x.sort)
                .unwrap_or(i32::MAX)
        };
        // The title's own powers first, as Figma lists them, then the extras.
        let base = defaults_now.get();
        in_order.sort_by_key(|(k, _)| (!base.contains_key(k), sort_of(k)));
        let any_power = !in_order.is_empty();
        let powers = in_order
            .into_iter()
            .map(|(k, (v, e))| {
                let name = cat
                    .powers
                    .iter()
                    .find(|x| x.key == k)
                    .map(|x| x.name.pick(lang.tag()).to_string())
                    .unwrap_or(k);
                let how = match (v, e) {
                    (true, true) => t(lang, "give-view-edit", None),
                    (true, false) => t(lang, "people-power-view", None),
                    _ => t(lang, "people-power-edit", None),
                };
                view! { <ListRow title=name end=RowEnd::Value(Signal::stored(how)) /> }
            })
            .collect_view();
        let mut b = FluentArgs::new();
        b.set("first", first_name(&p.full_name));
        b.set("gender", p.gender.clone().unwrap_or_else(|| "other".into()));
        let banner = match state.get() {
            GiveState::Failed(code) => {
                let mut c = FluentArgs::new();
                c.set("first", first_name(&p.full_name));
                c.set("code", code);
                c.set("n", names.len());
                Some(
                    view! {
                        <p class="form-message form-message-error t-label-regular" role="alert">
                            <IconView icon=Icon::Alert size=18 />
                            <span>{t(lang, "give-failed", Some(&c))}</span>
                        </p>
                    }
                    .into_any(),
                )
            }
            GiveState::Done => Some(
                view! {
                    <p class="form-message form-message-success t-label-regular" role="status">
                        <IconView icon=Icon::Check size=18 />
                        <span>{t(lang, "give-done-banner", Some(&b))}</span>
                    </p>
                }
                .into_any(),
            ),
            _ => None,
        };
        let titles_row = (!names.is_empty()).then(|| {
            let key = if names.len() == 1 { "give-row-title" } else { "give-row-titles" };
            view! { <ListRow title=t(lang, key, None) end=RowEnd::Value(Signal::stored(names.join(", "))) /> }
        });
        let note = (state.get() != GiveState::Done).then(|| {
            let key = if names.is_empty() {
                "give-note-powers"
            } else {
                "give-note"
            };
            view! { <p class="give-lead t-body">{t(lang, key, Some(&b))}</p> }
        });
        view! {
            {banner}
            <ListCard>
                <ListRow title=t(lang, "give-row-person", None) end=RowEnd::Value(Signal::stored(p.full_name.clone())) />
                {titles_row}
                <ListRow title=t(lang, "give-row-where", None) end=RowEnd::Value(Signal::stored(place)) />
            </ListCard>
            {any_power.then(|| view! {
                <h2 class="give-review-powers t-title">{t(lang, "people-powers", None)}</h2>
                <ListCard>{powers}</ListCard>
            })}
            {note}
        }
        .into_any()
    };

    let can_next = move || match step.get() {
        1 => person.get().is_some(),
        2 => titles.get().is_some(),
        3 => !given.get().is_empty(),
        4 => !one.get() || place_name.with(Option::is_some),
        _ => true,
    };
    let give = move || {
        let Some(p) = picked.get_untracked() else {
            return;
        };
        let defaults = defaults_now.get_untracked();
        let only_there = one.get_untracked();
        let counts = |k: &str| !only_there || untrack(|| per_event(k));
        let extras = extras
            .get_untracked()
            .into_iter()
            .filter(|(k, _)| counts(k))
            .filter(|(k, (v, e))| {
                let (dv, de) = defaults.get(k).copied().unwrap_or((false, false));
                (*v && !dv) || (*e && !de)
            })
            .map(|(key, (view, edit))| GivenPower { key, view, edit })
            .collect();
        // Only cuts of what the ticked titles still give.
        let cuts = cuts
            .get_untracked()
            .into_iter()
            .filter(|(k, _)| counts(k))
            .filter_map(|(key, (cv, ce))| {
                let (dv, de) = defaults.get(&key).copied().unwrap_or((false, false));
                let (view, edit) = (cv && dv, ce && de);
                (view || edit).then_some(GivenPower { key, view, edit })
            })
            .collect();
        on_give.run(GiveRequest {
            person: p,
            titles: ticked.get_untracked(),
            extras,
            cuts,
            event: only_there.then(|| place.get_untracked()),
            lasts: if only_there && place_until.get_untracked() == "event" {
                Lasts::Event
            } else if only_there || until.get_untracked() == "always" {
                Lasts::Always
            } else {
                Lasts::Mandate
            },
        });
    };
    let back = move || {
        if step.get_untracked() <= 1 {
            on_cancel.run(());
        } else {
            if matches!(state.get_untracked(), GiveState::Failed(_)) {
                state.set(GiveState::Idle);
            }
            step.update(|s| *s -= 1);
        }
    };
    let again = move || {
        state.set(GiveState::Idle);
        ticked.set(Vec::new());
        extras.set(BTreeMap::new());
        step.set(2);
    };

    let actions = move || {
        let done = state.get() == GiveState::Done;
        let s = step.get();
        if done {
            let id = picked.get().unwrap_or_default();
            let mut a = FluentArgs::new();
            a.set(
                "first",
                person
                    .get()
                    .map(|p| first_name(&p.full_name))
                    .unwrap_or_default(),
            );
            let open = t(ui.lang.get(), "give-open-profile", Some(&a));
            return view! {
                <Button label=tr("give-another") kind=ButtonKind::Secondary on_click=Callback::new(move |_| again()) />
                <Button label=Signal::stored(open) on_click=Callback::new(move |_| on_open_profile.run(id.clone())) />
            }
            .into_any();
        }
        let back_label = if s == 1 {
            tr("give-cancel")
        } else {
            tr("give-back")
        };
        let primary = if s < 5 {
            view! { <Button label=tr("give-next") disabled=Signal::derive(move || !can_next()) on_click=Callback::new(move |_| step.update(|s| *s += 1)) /> }.into_any()
        } else {
            let n = ticked.get().len();
            let key = match (&state.get(), n) {
                (GiveState::Failed(_), _) => "me-retry",
                (_, 0) => "give-the-powers",
                (_, 1) => "give-the-title",
                _ => "give-the-titles",
            };
            view! {
                <Button label=tr(key) busy=Signal::derive(move || state.get() == GiveState::Giving)
                    on_click=Callback::new(move |_| give()) />
            }
            .into_any()
        };
        view! {
            <Button label=back_label kind=ButtonKind::Quiet on_click=Callback::new(move |_| back()) />
            {primary}
        }
        .into_any()
    };

    let body = move || match step.get() {
        1 => step_person().into_any(),
        2 => step_titles().into_any(),
        3 => step_powers().into_any(),
        4 => step_where().into_any(),
        _ => step_review().into_any(),
    };

    view! {
        <div class="give" class:give-phone=phone>
            {phone.then(|| view! {
                <nav class="auth-nav give-nav">
                    <IconButton icon=Icon::Back label=tr("go-back") on_click=Callback::new(move |_| back()) />
                </nav>
            })}
            <h1 class="give-heading t-large-title">{heading}</h1>
            <nav class="give-steps" aria-label=tr("give-steps")>{steps}</nav>
            <div class="give-body">{body}</div>
            <div class="give-actions">{actions}</div>
        </div>
    }
}

/// The debug page `#give-<step>`: person, titles, powers, where, where-one, review, review-one, giving, error,
/// done; Figma's Amina Belkacem and Media team (134:19832 to 134:21745).
#[cfg(debug_assertions)]
#[component]
pub fn GiveTitlePreview(state: String) -> impl IntoView {
    use crate::screens::shell::{PcShell, Tool, use_pc};
    let ar = expect_context::<Ui>().lang.get_untracked() == Lang::Ar;
    let people: Vec<Person> = serde_json::from_value(serde_json::json!([
        { "id": "p2", "full_name": if ar { "أمينة بلقاسم" } else { "Amina Belkacem" }, "username": "amina.bk",
          "level": "L3", "group": "2", "since": "2025-10-01", "gender": "female",
          "titles": [{ "name": "Member", "builtin": "member" }] },
        { "id": "p3", "full_name": "Yacine Ouali", "username": "yacine.o", "since": "2024-10-01", "titles": [] }
    ]))
    .unwrap();
    let titles: Vec<GivableTitle> = serde_json::from_value(serde_json::json!([
        { "id": "t1", "builtin": "media_team", "name": "Media team", "allowed": true, "powers": [
            { "key": "pictures", "view": true, "edit": true }, { "key": "certificate_designs", "view": true, "edit": true },
            { "key": "workshops", "view": true, "edit": false } ] },
        { "id": "t2", "builtin": "mentor", "name": "Mentor", "allowed": true, "per_workshop": true },
        { "id": "t3", "builtin": "teacher", "name": "Teacher", "allowed": true },
        { "id": "t4", "builtin": "head_of_logistics", "name": "Head of logistics", "allowed": true },
        { "id": "t5", "builtin": "vice_president", "name": "Vice president", "allowed": true },
        { "id": "t6", "builtin": "president", "name": "President", "allowed": false, "all_powers": true },
        { "id": "t7", "builtin": "member", "name": "Member", "allowed": true }
    ]))
    .unwrap();
    let catalogue: Catalogue = serde_json::from_value(serde_json::json!({
        "groups": [
            { "key": "workshops", "sort": 1, "name": { "en": "Workshops", "fr": "Ateliers", "ar": "الورشات" } },
            { "key": "people", "sort": 2, "name": { "en": "People", "fr": "Personnes", "ar": "الأشخاص" } },
            { "key": "media", "sort": 3, "name": { "en": "Media", "fr": "Médias", "ar": "الإعلام" } }
        ],
        "powers": [
            { "key": "workshops", "sort": 1, "per_event": true, "grp": "workshops", "name": { "en": "Workshops and applicants", "fr": "Ateliers et candidats", "ar": "الورشات والمترشحون" } },
            { "key": "attendance", "sort": 2, "per_event": true, "grp": "workshops", "name": { "en": "Attendance", "fr": "Présence", "ar": "الحضور" } },
            { "key": "people", "sort": 3, "per_event": false, "grp": "people", "name": { "en": "People and profile answers", "fr": "Personnes et réponses du profil", "ar": "الأشخاص وإجابات الملف" } },
            { "key": "titles", "sort": 4, "per_event": false, "grp": "people", "name": { "en": "Titles and powers", "fr": "Titres et pouvoirs", "ar": "الألقاب والصلاحيات" } },
            { "key": "pictures", "sort": 5, "per_event": true, "grp": "media", "name": { "en": "Pictures and tags", "fr": "Photos et tags", "ar": "الصور والوسوم" } },
            { "key": "certificate_designs", "sort": 6, "per_event": false, "grp": "media", "name": { "en": "Certificate designs", "fr": "Modèles de certificats", "ar": "تصاميم الشهادات" } }
        ]
    }))
    .unwrap();
    let (step, give) = match state.as_str() {
        "person" => (1, GiveState::Idle),
        "titles" => (2, GiveState::Idle),
        "powers" => (3, GiveState::Idle),
        "where" | "where-one" => (4, GiveState::Idle),
        "giving" => (5, GiveState::Giving),
        "error" => (5, GiveState::Failed("D-500".into())),
        "done" => (5, GiveState::Done),
        _ => (5, GiveState::Idle),
    };
    let start = (step > 1).then(|| "p2".to_string());
    let ticked = (step > 1).then(|| vec!["t1".to_string()]);
    let people = StoredValue::new(people);
    let titles = StoredValue::new(titles);
    let catalogue = StoredValue::new(catalogue);
    let nothing = Callback::new(|_| ());
    let one = matches!(state.as_str(), "where-one" | "review-one");
    let give = StoredValue::new(give);
    let start = StoredValue::new(start);
    let ticked = StoredValue::new(ticked);
    let screen = move |phone: bool| {
        let st = RwSignal::new(give.get_value());
        let picked = start.get_value();
        let ticked = ticked.get_value();
        view! {
            <GiveTitle people=Some(people.get_value()) titles=Some(titles.get_value())
                places=vec![GivePlace { id: "w1".into(), name: "Roboko 2027".into() }]
                start_place=if one { "w1".to_string() } else { String::new() }
                catalogue=catalogue.get_value() today=(2026, 12) state=st phone=phone
                on_give=Callback::new(move |_| st.set(GiveState::Done)) on_cancel=nothing
                on_open_profile=Callback::new(|_| ())
                start_step=step start_person=picked.unwrap_or_default() start_ticked=ticked.unwrap_or_default() />
        }
    };
    let pc = use_pc();
    view! {
        <Show when=move || pc.get() fallback=move || view! { <div class="edit-phone">{screen(true)}</div> }>
            <PcShell expanded=RwSignal::new(true)
                tools=Signal::stored(vec![Tool::People, Tool::WorkshopManagement, Tool::CheckIn, Tool::Media, Tool::Logistics])
                selected=RwSignal::new("people")>
                {screen(false)}
            </PcShell>
        </Show>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mandate_runs_september_to_august() {
        assert_eq!(mandate_years(2026, 12), "2026\u{2013}2027");
        assert_eq!(mandate_years(2027, 3), "2026\u{2013}2027");
        assert_eq!(mandate_years(2027, 9), "2027\u{2013}2028");
    }

    #[test]
    fn ticked_titles_join_their_powers() {
        let titles: Vec<GivableTitle> = serde_json::from_value(serde_json::json!([
            { "id": "a", "name": "Media team", "allowed": true, "powers": [
                { "key": "pictures", "view": true, "edit": true }, { "key": "workshops", "view": true, "edit": false } ] },
            { "id": "b", "name": "Logistics", "allowed": true, "powers": [
                { "key": "workshops", "view": false, "edit": true } ] },
            { "id": "c", "name": "President", "allowed": false }
        ]))
        .unwrap();
        let m = defaults(&titles, &["a".into(), "b".into()]);
        assert_eq!(m.get("workshops"), Some(&(true, true)));
        assert_eq!(m.get("pictures"), Some(&(true, true)));
        let left = offered(&titles, &["Logistics".into()]);
        assert_eq!(left.len(), 1, "held and not-mine titles are left out");
    }
}
