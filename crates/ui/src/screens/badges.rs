//! Badges and stars for whoever gives them (P8.01, PC 316:52445 to 60402), from People: the
//! badges and their rules, what waits to be confirmed, the star rules, the stars to give.

use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::badges::{Added, Badge, BadgesAdmin, Due, Holder, StarRules, Waiting};
use wameedh_supa::people::FoundPerson;

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, Checkbox, ChoiceGroup, ChoiceOption, IconButton, ListCard, ListRow, RowEnd,
    Sheet, SkeletonRow, StateBlock, Switch, TextField,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::badge_form::{BadgeEditor, BadgeForm, ConditionRows, Conditions};
use crate::screens::badge_words::{BadgeMark, about, met_line, name, rule_line};
use crate::screens::certificates_confirm::{with, with_n};
use crate::screens::contacts::{Avatar, comma, day, offline_line};
use crate::screens::logistics_words::of;
use crate::screens::no_posts::Finder;
use crate::screens::people::title_name;
use crate::screens::ticket_words::first_name;
use crate::shared::load::{Load, load_error};
use crate::shared::names::PersonName;

pub type BadgesState = Load<BadgesAdmin>;

/// What Undo takes back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Undo {
    Badges(String),
    /// Whose star, and which step.
    Star(String, String),
}

/// The green line after something was done.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Said {
    pub text: String,
    pub undo: Option<Undo>,
}

/// A number of the star rules being changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Number {
    Every,
    Most,
}

#[derive(Clone, Copy)]
pub struct BadgesLook {
    /// "badges", "waiting", "rules" or "due".
    pub tab: RwSignal<String>,
    /// (badge, person) ticked in To confirm.
    pub picked: RwSignal<Vec<(String, String)>>,
    pub said: RwSignal<Option<Said>>,
    pub failed: RwSignal<Option<String>>,
    pub busy: RwSignal<bool>,
    pub form: BadgeForm,
    /// The badge being given, and who has it already.
    pub giving: RwSignal<Option<Badge>>,
    pub give_open: RwSignal<bool>,
    pub finder: Finder,
    /// Chosen to be given it.
    pub to: RwSignal<Vec<FoundPerson>>,
    pub holders: RwSignal<Option<Vec<Holder>>>,
    pub deleting: RwSignal<bool>,
    pub number_open: RwSignal<bool>,
    pub number: RwSignal<Number>,
    pub typed: RwSignal<String>,
    pub points_open: RwSignal<bool>,
    /// Check-ins, tickets, helping.
    pub points: [RwSignal<String>; 3],
    pub rule_open: RwSignal<bool>,
    pub rule: Conditions,
}

impl BadgesLook {
    pub fn new() -> Self {
        Self {
            tab: RwSignal::new("badges".into()),
            picked: RwSignal::new(Vec::new()),
            said: RwSignal::new(None),
            failed: RwSignal::new(None),
            busy: RwSignal::new(false),
            form: BadgeForm::new(),
            giving: RwSignal::new(None),
            give_open: RwSignal::new(false),
            finder: Finder::new(),
            to: RwSignal::new(Vec::new()),
            holders: RwSignal::new(None),
            deleting: RwSignal::new(false),
            number_open: RwSignal::new(false),
            number: RwSignal::new(Number::Every),
            typed: RwSignal::new(String::new()),
            points_open: RwSignal::new(false),
            points: std::array::from_fn(|_| RwSignal::new(String::new())),
            rule_open: RwSignal::new(false),
            rule: Conditions::new(),
        }
    }

    pub fn clear(&self) {
        self.tab.set("badges".into());
        self.picked.set(Vec::new());
        self.said.set(None);
        self.failed.set(None);
        self.form.close();
        for open in [
            self.give_open,
            self.deleting,
            self.number_open,
            self.points_open,
            self.rule_open,
        ] {
            open.set(false);
        }
    }

    /// Opens the window that gives a badge by hand.
    pub fn give(&self, b: Badge) {
        self.finder.words.set(String::new());
        self.to.set(Vec::new());
        self.holders.set(None);
        self.giving.set(Some(b));
        self.give_open.set(true);
    }
}

impl Default for BadgesLook {
    fn default() -> Self {
        Self::new()
    }
}

/// What the page asks for; its section answers.
#[derive(Clone, Copy)]
pub struct Acts {
    pub active: Callback<(String, bool)>,
    pub file: Callback<web_sys::File>,
    pub save: Callback<()>,
    pub delete: Callback<()>,
    /// (badge, person) pairs, confirmed or not now.
    pub decide: Callback<(Vec<(String, String)>, bool)>,
    pub give: Callback<()>,
    /// Takes the badge being given back from someone.
    pub take: Callback<Holder>,
    pub undo: Callback<Undo>,
    pub rules: Callback<StarRules>,
    /// Gives the star, or not now.
    pub star: Callback<(Due, bool)>,
    pub retry: Callback<()>,
    pub back: Callback<()>,
}

/// "Badges confirmed for Yanis and Lina. They see them now."
pub fn confirmed(lang: Lang, names: &[String]) -> String {
    let mut each: Vec<String> = Vec::new();
    for n in names {
        let n = first_name(n);
        if !each.contains(&n) {
            each.push(n);
        }
    }
    match (each.as_slice(), names.len()) {
        ([a], 1) => with(lang, "bdg-confirmed-one", &[("a", a.clone())]),
        ([a, b], 2) => with(
            lang,
            "bdg-confirmed-two",
            &[("a", a.clone()), ("b", b.clone())],
        ),
        (_, n) => with_n(lang, "bdg-confirmed-n", n),
    }
}

/// "Media team. 104 points, crossed 100 on Tue 8 Dec".
fn due_line(lang: Lang, d: &Due, this_year: i32) -> String {
    let titles = d
        .titles
        .iter()
        .map(|x| title_name(lang, x.builtin.as_deref(), &x.name))
        .collect::<Vec<_>>()
        .join(comma(lang));
    let met = match (&d.why, d.points, d.line) {
        (Some(w), ..) => met_line(lang, w, &d.day, this_year),
        (None, Some(points), Some(line)) => with(
            lang,
            "bdg-due-line",
            &[
                ("points", with_n(lang, "bdg-points", points as usize)),
                ("line", line.to_string()),
                ("day", day(lang, &d.day, this_year)),
            ],
        ),
        _ => day(lang, &d.day, this_year),
    };
    if titles.is_empty() {
        met
    } else {
        format!("{titles}. {met}")
    }
}

/// "Check-ins, tickets done, helping at events": what counts.
fn sources(lang: Lang, r: &StarRules) -> String {
    let on = [
        (r.check_in, "bdg-from-check_in", "bdg-from-check_in"),
        (r.ticket, "bdg-from-ticket", "bdg-from-low-ticket"),
        (r.helped, "bdg-from-helped", "bdg-from-low-helped"),
    ];
    let mut said: Vec<String> = Vec::new();
    for (worth, first, then) in on {
        if worth > 0 {
            said.push(t(lang, if said.is_empty() { first } else { then }, None));
        }
    }
    if said.is_empty() {
        t(lang, "bdg-from-none", None)
    } else {
        said.join(comma(lang))
    }
}

/// A whole number typed between two others.
fn between(typed: &str, from: u32, to: u32) -> Option<u32> {
    typed
        .trim()
        .parse()
        .ok()
        .filter(|n| (from..=to).contains(n))
}

#[component]
pub fn BadgesPage(
    #[prop(into)] state: Signal<BadgesState>,
    look: BadgesLook,
    acts: Acts,
    #[prop(into)] offline: Signal<bool>,
    #[prop(into)] loaded_at: Signal<Option<String>>,
    this_year: i32,
    phone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let all = Memo::new(move |_| match state.get() {
        Load::Ready(a) => Some(a),
        _ => None,
    });
    let may = Memo::new(move |_| all.with(|a| a.as_ref().is_some_and(|a| a.may)));
    let stopped = Signal::derive(move || offline.get() || look.busy.get());
    let form = look.form;
    let tab = Memo::new(move |_| look.tab.get());
    let workshops =
        Signal::derive(move || all.with(|a| a.as_ref().map_or(vec![], |a| a.workshops.clone())));
    let named =
        move |id: &str| workshops.with(|l| l.iter().find(|w| w.id == id).map(|w| w.name.clone()));

    let tabs = Signal::derive(move || {
        let lang = ui.lang.get();
        let n = all.with(|a| {
            a.as_ref()
                .map_or((0, 0), |a| (a.waiting.len(), a.due.len()))
        });
        let counted = |some: &str, none: &str, n: usize| {
            if n > 0 {
                with_n(lang, some, n)
            } else {
                t(lang, none, None)
            }
        };
        [
            ("badges", t(lang, "bdg-tab-badges", None)),
            (
                "waiting",
                counted("bdg-tab-waiting", "bdg-tab-waiting-none", n.0),
            ),
            ("rules", t(lang, "bdg-tab-rules", None)),
            ("due", counted("bdg-tab-due", "bdg-tab-due-none", n.1)),
        ]
        .map(|(value, label)| ChoiceOption {
            value: value.into(),
            label,
        })
        .to_vec()
    });

    // The badges --------------------------------------------------------------
    let badge = move |lang: Lang, b: Badge| {
        let title = name(lang, b.builtin.as_deref(), &b.name);
        let line = if b.by_hand {
            match about(lang, b.builtin.as_deref(), b.about.as_deref()) {
                Some(a) => with(lang, "bdg-by-hand-about", &[("about", a)]),
                None => t(lang, "bdg-by-hand-line", None),
            }
        } else {
            let key = if b.silent {
                "bdg-by-rule-silent"
            } else {
                "bdg-by-rule-confirm"
            };
            with(lang, key, &[("rule", rule_line(lang, &b.rules, named))])
        };
        let on = RwSignal::new(b.active);
        let id = b.id.clone();
        let was = b.active;
        Effect::new(move |first: Option<()>| {
            let now = on.get();
            if first.is_some() && now != was {
                acts.active.run((id.clone(), now));
            }
        });
        let people = with_n(lang, "bdg-people", b.people as usize);
        let says = with(lang, "bdg-on", &[("badge", title.clone())]);
        let (icon, picture) = (b.icon.clone(), b.picture.clone());
        let b = StoredValue::new(b);
        view! {
            <li class="bdg-row">
                <button type="button" class="bdg-open" disabled=move || !may.get()
                    on:click=move |_| b.with_value(|b| form.fill(ui.lang.get_untracked(), Some(b)))>
                    <BadgeMark icon=icon picture=Signal::stored(picture) size=40 />
                    <span class="bdg-text">
                        <span class="bdg-name t-body-strong" dir="auto">{title}</span>
                        <span class="t-caption">{line}</span>
                    </span>
                </button>
                <button type="button" class="bdg-count t-caption" on:click=move |_| look.give(b.get_value())>{people}</button>
                <Switch on=on label=says disabled=Signal::derive(move || stopped.get() || !may.get()) />
            </li>
        }
    };
    let badges = move |lang: Lang, a: &BadgesAdmin| {
        let rows = a
            .badges
            .iter()
            .cloned()
            .map(|b| badge(lang, b))
            .collect_view();
        view! { <ul class="bdg-list">{rows}</ul> }.into_any()
    };

    // To confirm --------------------------------------------------------------
    let waiting_row = move |lang: Lang, w: Waiting| {
        let pair = StoredValue::new((w.badge.clone(), w.person.clone()));
        let on = RwSignal::new(pair.with_value(|p| look.picked.with_untracked(|l| l.contains(p))));
        Effect::new(move |_| {
            let on = on.get();
            let pair = pair.get_value();
            if look.picked.with_untracked(|l| l.contains(&pair)) != on {
                look.picked.update(|l| {
                    if on {
                        l.push(pair);
                    } else {
                        l.retain(|x| *x != pair);
                    }
                });
            }
        });
        let title = format!(
            "\u{2068}{}\u{2069}{}{}",
            w.who,
            comma(lang),
            name(lang, w.builtin.as_deref(), &w.name)
        );
        let line = met_line(lang, &w.why, &w.day, this_year);
        let pick = with(lang, "bdg-pick", &[("name", w.who.clone())]);
        let decide = move |give: bool| {
            Callback::new(move |()| acts.decide.run((vec![pair.get_value()], give)))
        };
        view! {
            <li class="bdg-row bdg-person">
                {may.get().then(|| view! { <Checkbox checked=on label=pick disabled=stopped /> })}
                <Avatar name=w.who.clone() />
                <span class="bdg-text">
                    <span class="bdg-name t-body-strong">{title}</span>
                    <span class="t-caption">{line}</span>
                </span>
                {may.get().then(|| view! {
                    <span class="bdg-acts">
                        <Button label=tr("bdg-not-now") kind=ButtonKind::Quiet disabled=stopped on_click=decide(false) />
                        <Button label=tr("bdg-confirm") kind=ButtonKind::Secondary disabled=stopped on_click=decide(true) />
                    </span>
                })}
            </li>
        }
    };
    let waiting = move |lang: Lang, a: &BadgesAdmin| {
        if a.waiting.is_empty() {
            return view! { <StateBlock icon=Icon::Check title=tr("bdg-waiting-none") body=tr("bdg-waiting-none-body") /> }.into_any();
        }
        let rows = a
            .waiting
            .iter()
            .cloned()
            .map(|w| waiting_row(lang, w))
            .collect_view();
        let some = move || look.picked.with(|l| !l.is_empty());
        let both = move |give: bool| {
            Callback::new(move |()| acts.decide.run((look.picked.get_untracked(), give)))
        };
        view! {
            <Show when=move || !some()><p class="bdg-lead t-body">{tr("bdg-waiting-lead")}</p></Show>
            <ul class="bdg-list">{rows}</ul>
            <Show when=some>
                <div class="bdg-foot">
                    <span class="bdg-lead t-body">{move || with_n(ui.lang.get(), "hi-n-selected", look.picked.with(Vec::len))}</span>
                    <Button label=tr("bdg-not-now") kind=ButtonKind::Quiet disabled=stopped on_click=both(false) />
                    <Button label=Signal::derive(move || with_n(ui.lang.get(), "bdg-confirm-n", look.picked.with(Vec::len)))
                        busy=look.busy disabled=offline on_click=both(true) />
                </div>
            </Show>
        }
        .into_any()
    };

    // The star rules ----------------------------------------------------------
    let stars_now = move || {
        all.with_untracked(|a| a.as_ref().map(|a| a.stars.clone()))
            .unwrap_or_default()
    };
    let mode = RwSignal::new(String::new());
    Effect::new(move |_| {
        if let Some(m) = all.with(|a| a.as_ref().map(|a| a.stars.mode.clone())) {
            mode.set(m);
        }
    });
    Effect::new(move |_| {
        let m = mode.get();
        let now = stars_now();
        if !m.is_empty() && !now.mode.is_empty() && m != now.mode {
            acts.rules.run(StarRules { mode: m, ..now });
        }
    });
    let modes = Signal::derive(move || {
        let lang = ui.lang.get();
        ["decide", "suggest", "give"]
            .map(|m| ChoiceOption {
                value: m.into(),
                label: t(lang, &format!("bdg-mode-{m}"), None),
            })
            .to_vec()
    });
    let number = move |which: Number| {
        Callback::new(move |()| {
            let r = stars_now();
            look.number.set(which);
            look.typed.set(
                match which {
                    Number::Every => r.every,
                    Number::Most => r.most,
                }
                .to_string(),
            );
            look.number_open.set(true);
        })
    };
    let points = Callback::new(move |()| {
        let r = stars_now();
        for (s, n) in look.points.iter().zip([r.check_in, r.ticket, r.helped]) {
            s.set(n.to_string());
        }
        look.points_open.set(true);
    });
    let rules = move |lang: Lang, a: &BadgesAdmin| {
        let r = a.stars.clone();
        let may = a.may;
        let row = move |title: &'static str, caption: String, on: Callback<()>| {
            if may {
                view! { <ListRow title=tr(title) caption=caption end=RowEnd::Chevron on_click=on /> }
                    .into_any()
            } else {
                view! { <ListRow title=tr(title) caption=caption end=RowEnd::Nothing /> }.into_any()
            }
        };
        // Deciding alone, nothing is counted towards a star.
        let counts = r.mode != "decide";
        let added = r
            .more
            .iter()
            .map(|m| {
                let id = m.id.clone();
                let line = rule_line(lang, &m.rules, named);
                let off = Callback::new(move |()| {
                    let mut now = stars_now();
                    now.more.retain(|x| x.id != id);
                    acts.rules.run(now);
                });
                view! {
                    <div class="row">
                        <span class="row-text">
                            <span class="row-title t-body">{line}</span>
                            <span class="row-caption t-caption">{tr("bdg-star-when")}</span>
                        </span>
                        {may.then(|| view! { <IconButton icon=Icon::Close label=tr("bdg-remove-rule") disabled=stopped on_click=off /> })}
                    </div>
                }
            })
            .collect_view();
        let has_added = !r.more.is_empty();
        let room = r.more.len() < 10;
        let rows = [
            row(
                "bdg-every",
                with_n(lang, "bdg-points", r.every as usize),
                number(Number::Every),
            ),
            row(
                "bdg-most",
                with_n(lang, "bdg-most-n", r.most as usize),
                number(Number::Most),
            ),
            row("bdg-from", sources(lang, &r), points),
        ]
        .into_iter()
        .collect_view();
        view! {
            <p class="bdg-lead t-body">{tr("bdg-rules-lead")}</p>
            {may.then(|| view! { <div class="choice-bare"><ChoiceGroup label=tr("bdg-mode") options=modes value=mode /></div> })}
            {counts.then(|| view! {
                <ListCard>{rows}</ListCard>
                {has_added.then(|| view! { <ListCard>{added}</ListCard> })}
                {(may && room).then(|| view! {
                    <div class="bdg-wide">
                        <Button label=tr("bdg-add-rule") kind=ButtonKind::Secondary disabled=stopped
                            on_click=Callback::new(move |()| { look.rule.fill(&[]); look.rule_open.set(true); }) />
                    </div>
                })}
            })}
        }
        .into_any()
    };

    // The stars to give -------------------------------------------------------
    let due = move |lang: Lang, a: &BadgesAdmin| {
        if a.due.is_empty() {
            let why = match a.stars.mode.as_str() {
                "decide" => "bdg-due-decide-body",
                "give" => "bdg-due-give-body",
                _ => "bdg-due-none-body",
            };
            return view! { <StateBlock icon=Icon::Star title=tr("bdg-due-none") body=tr(why) /> }
                .into_any();
        }
        let lead = if a.stars.more.is_empty() {
            with(
                lang,
                "bdg-due-lead",
                &[("points", with_n(lang, "bdg-points", a.stars.every as usize))],
            )
        } else {
            t(lang, "bdg-due-lead-more", None)
        };
        let may = a.may;
        let rows = a
            .due
            .iter()
            .cloned()
            .map(|d| {
                let line = due_line(lang, &d, this_year);
                let who = d.who.clone();
                let d = StoredValue::new(d);
                let star =
                    move |give: bool| Callback::new(move |()| acts.star.run((d.get_value(), give)));
                view! {
                    <li class="bdg-row bdg-person">
                        <Avatar name=who.clone() />
                        <span class="bdg-text">
                            <span class="bdg-name t-body-strong" dir="auto">{who}</span>
                            <span class="t-caption">{line}</span>
                        </span>
                        {may.then(|| view! {
                            <span class="bdg-acts">
                                <Button label=tr("bdg-not-now") kind=ButtonKind::Quiet disabled=stopped on_click=star(false) />
                                <Button label=tr("bdg-give-star") kind=ButtonKind::Secondary disabled=stopped on_click=star(true) />
                            </span>
                        })}
                    </li>
                }
            })
            .collect_view();
        view! { <p class="bdg-lead t-body">{lead}</p><ul class="bdg-list">{rows}</ul> }.into_any()
    };

    let body = move || {
        let lang = ui.lang.get();
        if let Load::Error(code) = state.get() {
            return load_error(lang, "bdg-error", code, acts.retry);
        }
        all.with(|a| match a {
            None => view! { <div aria-busy="true">{(0..6).map(|_| view! { <SkeletonRow /> }).collect_view()}</div> }.into_any(),
            Some(a) => match tab.get().as_str() {
                "waiting" => waiting(lang, a),
                "rules" => rules(lang, a),
                "due" => due(lang, a),
                _ => badges(lang, a),
            },
        })
    };
    let message = move || {
        let lang = ui.lang.get();
        if let Some(code) = look.failed.get() {
            return Some(view! {
                <p class="form-message form-message-error t-label-regular" role="alert">
                    <IconView icon=Icon::Alert size=18 /><span>{with(lang, "bdg-failed", &[("code", code)])}</span>
                </p>
            }.into_any());
        }
        let said = look.said.get()?;
        let undo = said.undo.map(|u| view! {
            " "
            <button type="button" class="link-button" disabled=stopped on:click=move |_| acts.undo.run(u.clone())>{tr("past-undo")}</button>
        });
        Some(
            view! {
                <p class="form-message form-message-success t-label-regular" role="status">
                    <IconView icon=Icon::Check size=18 /><span>{said.text}{undo}</span>
                </p>
            }
            .into_any(),
        )
    };

    // The windows -------------------------------------------------------------
    let give_title = Signal::derive(move || {
        let lang = ui.lang.get();
        let badge = look.giving.with(|b| {
            b.as_ref()
                .map(|b| name(lang, b.builtin.as_deref(), &b.name))
                .unwrap_or_default()
        });
        with(lang, "bdg-give", &[("badge", badge)])
    });
    let found = move || {
        let lang = ui.lang.get();
        let has = look.holders.get().unwrap_or_default();
        // Whoever is chosen stays in sight while another is looked for.
        let mut list = look.to.get_untracked();
        for p in look.finder.found.get() {
            if !list.iter().any(|x| x.id == p.id) && !has.iter().any(|h| h.id == p.id) {
                list.push(p);
            }
        }
        let rows = list
            .into_iter()
            .map(|p| {
                let on = RwSignal::new(look.to.with_untracked(|l| l.iter().any(|x| x.id == p.id)));
                let caption = p
                    .title
                    .as_ref()
                    .map(|n| title_name(lang, p.builtin.as_deref(), n));
                let (who, x) = (p.name.clone(), StoredValue::new(p));
                Effect::new(move |_| {
                    let on = on.get();
                    let x = x.get_value();
                    if look.to.with_untracked(|l| l.iter().any(|y| y.id == x.id)) != on {
                        look.to.update(|l| {
                            if on {
                                l.push(x);
                            } else {
                                l.retain(|y| y.id != x.id);
                            }
                        });
                    }
                });
                view! {
                    <div class="bdg-found">
                        <Avatar name=who.clone() class="ct-avatar-small" />
                        <span class="bdg-text">
                            <span class="t-body" dir="auto">{who.clone()}</span>
                            {caption.map(|c| view! { <span class="t-caption">{c}</span> })}
                        </span>
                        <Checkbox checked=on label=who disabled=stopped />
                    </div>
                }
            })
            .collect_view();
        view! {
            {rows}
            {move || look.finder.none.get().then(|| view! { <p class="bdg-lead t-label-regular" role="status">{tr("bdg-nobody")}</p> })}
        }
    };
    let holders = move || {
        let lang = ui.lang.get();
        let list = look.holders.get()?;
        if list.is_empty() {
            return None;
        }
        let may = may.get();
        let rows = list
            .into_iter()
            .map(|h| {
                let on = day(lang, &h.day, this_year);
                let caption = match &h.by {
                    Some(by) => with(lang, "bdg-from-by", &[("day", on), ("by", of(lang, by))]),
                    None => on,
                };
                let off = with(lang, "bdg-take", &[("name", h.name.clone())]);
                let (id, who) = (h.id.clone(), h.name.clone());
                view! {
                    <div class="bdg-found">
                        <Avatar name=who.clone() class="ct-avatar-small" />
                        <span class="bdg-text">
                            <span class="t-body" dir="auto"><PersonName id=id name=who /></span>
                            <span class="t-caption">{caption}</span>
                        </span>
                        {may.then(|| view! {
                            <IconButton icon=Icon::Close label=off disabled=stopped on_click=Callback::new(move |()| acts.take.run(h.clone())) />
                        })}
                    </div>
                }
            })
            .collect_view();
        Some(view! {
            <h3 class="t-label bdg-have">{tr("bdg-have")}</h3>
            <div class="bdg-holders">{rows}</div>
        })
    };
    let give_label = Signal::derive(move || {
        let lang = ui.lang.get();
        match look.to.with(Vec::len) {
            0 => t(lang, "bdg-give-none", None),
            n => with_n(lang, "bdg-give-n", n),
        }
    });
    let range = move |typed: RwSignal<String>, from: u32, to: u32| {
        Signal::derive(move || {
            typed
                .with(|x| !x.trim().is_empty() && between(x, from, to).is_none())
                .then(|| {
                    with(
                        ui.lang.get(),
                        "bdg-number",
                        &[("from", from.to_string()), ("to", to.to_string())],
                    )
                })
        })
    };
    let limits = move || match look.number.get() {
        Number::Every => (1, 10_000),
        Number::Most => (1, 20),
    };
    let number_ok = Signal::derive(move || look.typed.with(|x| between(x, limits().0, limits().1)));
    let save_number = Callback::new(move |()| {
        let Some(n) = number_ok.get_untracked() else {
            return;
        };
        let mut r = stars_now();
        match look.number.get_untracked() {
            Number::Every => r.every = n,
            Number::Most => r.most = n,
        }
        look.number_open.set(false);
        acts.rules.run(r);
    });
    let points_ok = Signal::derive(move || {
        look.points
            .map(|p| p.with(|x| between(x, 0, 1000)))
            .into_iter()
            .collect::<Option<Vec<u32>>>()
    });
    let save_points = Callback::new(move |()| {
        let Some(n) = points_ok.get_untracked() else {
            return;
        };
        look.points_open.set(false);
        acts.rules.run(StarRules {
            check_in: n[0],
            ticket: n[1],
            helped: n[2],
            ..stars_now()
        });
    });
    let save_rule = Callback::new(move |()| {
        let mut r = stars_now();
        // The first number no rule has.
        let id = (1..)
            .map(|n| format!("r{n}"))
            .find(|id| !r.more.iter().any(|m| m.id == *id))
            .unwrap_or_default();
        r.more.push(Added {
            id,
            rules: look.rule.written(),
        });
        look.rule_open.set(false);
        acts.rules.run(r);
    });
    let cancel = move |open: RwSignal<bool>| {
        view! { <Button label=tr("profile-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |()| open.set(false)) /> }
    };
    let number_title = Signal::derive(move || {
        let key = match look.number.get() {
            Number::Every => "bdg-every",
            Number::Most => "bdg-most",
        };
        t(ui.lang.get(), key, None)
    });
    let number_label = Signal::derive(move || {
        let key = match look.number.get() {
            Number::Every => "bdg-points-label",
            Number::Most => "bdg-most-label",
        };
        t(ui.lang.get(), key, None)
    });
    let delete_title = Signal::derive(move || {
        let lang = ui.lang.get();
        let badge = form.was.with(|b| {
            b.as_ref()
                .map(|b| name(lang, b.builtin.as_deref(), &b.name))
                .unwrap_or_default()
        });
        with(lang, "bdg-delete-ask", &[("badge", badge)])
    });
    let number_wrong = Signal::derive(move || {
        let (from, to) = limits();
        range(look.typed, from, to).get()
    });
    let windows = view! {
        <Sheet open=look.give_open title=give_title form=true wide=true
            actions=Box::new(move || view! {
                {cancel(look.give_open)}
                <Button label=give_label busy=look.busy
                    disabled=Signal::derive(move || offline.get() || look.to.with(Vec::is_empty)) on_click=acts.give />
            }.into_any())>
            <Show when=move || may.get()>
                <TextField label=tr("bdg-find") value=look.finder.words autocomplete="off" />
                <div class="bdg-finding">{found}</div>
            </Show>
            {holders}
        </Sheet>
        <Sheet open=look.number_open title=number_title form=true wide=true
            actions=Box::new(move || view! {
                {cancel(look.number_open)}
                <Button label=tr("plog-save") disabled=Signal::derive(move || stopped.get() || number_ok.get().is_none()) on_click=save_number />
            }.into_any())>
            <TextField label=number_label value=look.typed inputmode="numeric" autocomplete="off" error=number_wrong />
        </Sheet>
        <Sheet open=look.points_open title=tr("bdg-from") body=tr("bdg-from-body") form=true wide=true
            actions=Box::new(move || view! {
                {cancel(look.points_open)}
                <Button label=tr("plog-save") disabled=Signal::derive(move || stopped.get() || points_ok.get().is_none()) on_click=save_points />
            }.into_any())>
            {["bdg-from-check_in", "bdg-from-ticket", "bdg-from-helped"].into_iter().zip(look.points).map(|(k, v)| view! {
                <TextField label=tr(k) value=v inputmode="numeric" autocomplete="off" error=range(v, 0, 1000) />
            }).collect_view()}
        </Sheet>
        <Sheet open=look.rule_open title=tr("bdg-add-rule-title") form=true wide=true
            actions=Box::new(move || view! {
                {cancel(look.rule_open)}
                <Button label=tr("bdg-add-rule") disabled=stopped on_click=save_rule />
            }.into_any())>
            <div class="bdg-narrow"><ConditionRows conditions=look.rule workshops=workshops /></div>
        </Sheet>
        <Sheet open=look.deleting title=delete_title body=tr("bdg-delete-body") form=true confirm_dialog=true
            actions=Box::new(move || view! {
                {cancel(look.deleting)}
                <Button label=tr("bdg-delete-do") kind=ButtonKind::Destructive busy=look.busy disabled=offline on_click=acts.delete />
            }.into_any()) />
    };

    let offline_note = move || {
        (offline.get() && all.with(Option::is_some))
            .then(|| offline_line(ui.lang.get(), loaded_at.get()))
    };
    let on_give = Callback::new(move |()| {
        if let Some(b) = form.was.get_untracked() {
            look.give(b);
        }
    });
    let new = move || {
        (tab.get() == "badges" && may.get() && !form.open.get()).then(|| view! {
            <Button label=tr("bdg-new") disabled=offline on_click=Callback::new(move |()| form.fill(ui.lang.get_untracked(), None)) />
        })
    };
    // Back leaves the form first.
    let back = Callback::new(move |()| {
        if form.open.get_untracked() {
            form.close();
        } else {
            acts.back.run(());
        }
    });
    // On a phone the tabs run past the edge: the chosen one comes into view.
    let tabs_box = NodeRef::<leptos::html::Div>::new();
    Effect::new(move |_| {
        tab.track();
        if !phone {
            return;
        }
        request_animation_frame(move || {
            let Some(Some(tabs)) = tabs_box.try_get_untracked() else {
                return;
            };
            if let (Ok(Some(row)), Ok(Some(on))) = (
                tabs.query_selector(".choice"),
                tabs.query_selector(".choice-chosen"),
            ) {
                let (r, o) = (
                    row.get_bounding_client_rect(),
                    on.get_bounding_client_rect(),
                );
                let by = o.left() + o.width() / 2.0 - r.left() - r.width() / 2.0;
                row.set_scroll_left(row.scroll_left() + by as i32);
            }
        });
    });
    let inner = view! {
        <div class="bdg-tabs choice-bare" node_ref=tabs_box><ChoiceGroup label=tr("bdg-title") options=tabs value=look.tab /></div>
        {offline_note}
        {message}
        <Show when=move || form.open.get() fallback=move || view! { <div class="bdg-body">{body}</div> }>
            <BadgeEditor form=form workshops=workshops offline=offline on_file=acts.file on_save=acts.save
                on_give=on_give on_delete=Callback::new(move |()| look.deleting.set(true)) />
        </Show>
    };
    if phone {
        return view! {
            <div class="ct ct-phone bdg">
                <div class="auth-nav give-nav ct-nav"><IconButton icon=Icon::Back label=tr("go-back") on_click=back /></div>
                <div class="ct-page">
                    <h1 class="t-large-title">{tr("bdg-title")}</h1>
                    {inner}
                </div>
                {move || new().map(|b| view! { <div class="ct-form-bar">{b}</div> })}
            </div>
            {windows}
        }
        .into_any();
    }
    view! {
        <div class="bdg bdg-pc pc-page">
            <nav class="auth-nav give-nav"><IconButton icon=Icon::Back label=tr("go-back") on_click=back /></nav>
            <div class="cs-head"><h1 class="t-large-title">{tr("bdg-title")}</h1>{new}</div>
            {inner}
        </div>
        {windows}
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain(s: String) -> String {
        s.replace(['\u{2068}', '\u{2069}'], "")
    }

    #[test]
    fn who_was_confirmed() {
        let names = |l: &[&str]| l.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert_eq!(
            plain(confirmed(
                Lang::En,
                &names(&["Yanis Belhadj", "Lina Saadi"])
            )),
            "Badges confirmed for Yanis and Lina. They see them now."
        );
        assert_eq!(
            plain(confirmed(Lang::En, &names(&["Yanis Belhadj"]))),
            "Badge confirmed for Yanis. They see it now."
        );
        // Two of the same person's.
        assert_eq!(
            plain(confirmed(
                Lang::En,
                &names(&["Yanis Belhadj", "Yanis Belhadj"])
            )),
            "2 badges confirmed. They see them now."
        );
    }

    #[test]
    fn a_star_to_give_says_its_points() {
        let d = Due {
            points: Some(104),
            line: Some(100),
            day: "2026-12-08".into(),
            titles: vec![wameedh_supa::inactive::Held {
                name: "Media team".into(),
                ..Default::default()
            }],
            ..Due::default()
        };
        assert_eq!(
            plain(due_line(Lang::En, &d, 2026)),
            "Media team. 104 points, crossed 100 on Tue 8 Dec"
        );
    }

    #[test]
    fn what_points_come_from() {
        let mut r = StarRules {
            check_in: 5,
            ticket: 15,
            helped: 15,
            ..StarRules::default()
        };
        assert_eq!(
            sources(Lang::En, &r),
            "Check-ins, tickets done, helping at events"
        );
        r.check_in = 0;
        assert_eq!(sources(Lang::En, &r), "Tickets done, helping at events");
        assert_eq!(between("12", 1, 20), Some(12));
        assert_eq!(between("21", 1, 20), None);
        assert_eq!(between("x", 1, 20), None);
    }
}
