//! P0.43 Audience rule editor (PC 35:5524, phone 457:7710): who can see something and who
//! can apply to it. Each part is a row of choices (Anyone, no account; Accounts; Members;
//! Conditions); Conditions shows boxes joined by "or", each a line of conditions joined by
//! "and": what it is about (a profile question, Title or Power), the comparison and the
//! answer, with a cross to remove it. Add condition adds to the last box, Add group a new
//! one. Beside it on PC (under it on a phone), "Matches today": how many accounts can see
//! it, how many of them can apply, and the condition that keeps the most out.
//!
//! The editor only edits `rule`; whoever shows it saves and counts (P1.14 and every
//! audience field). An unfinished condition says so above (135:26579); a save that
//! failed too (135:26776).

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use serde_json::{Value, json};
use wameedh_core::Lang;
use wameedh_supa::audience::{AudienceCount, AudienceRule, Condition, Part, Subjects};
use wameedh_supa::people::Catalogue;
use wameedh_supa::profile::QuestionKind;

use crate::app::Ui;
use crate::controls::menu::{MANY_SEP, split_many};
use crate::controls::{Button, ButtonKind, ChoiceMenu, IconButton};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::people::title_name;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    See,
    Apply,
}

fn part_of(rule: &AudienceRule, side: Side) -> &Part {
    match side {
        Side::See => &rule.see,
        Side::Apply => &rule.apply,
    }
}

fn part_mut(rule: &mut AudienceRule, side: Side) -> &mut Part {
    match side {
        Side::See => &mut rule.see,
        Side::Apply => &mut rule.apply,
    }
}

/// What a condition can be about, for its first dropdown.
#[derive(Clone, Debug, PartialEq)]
enum About {
    Question(QuestionKind),
    Title,
    Power,
    /// Picked people (851:162790).
    Person,
    /// Accepted in a workshop.
    Workshop,
}

fn about(c: &Condition, subjects: &Subjects) -> Option<About> {
    match c.on.as_str() {
        "title" => Some(About::Title),
        "power" => Some(About::Power),
        "person" => Some(About::Person),
        "workshop" => Some(About::Workshop),
        _ => subjects
            .questions
            .iter()
            .find(|q| q.key == c.key)
            .map(|q| About::Question(q.kind)),
    }
}

/// The comparisons each kind of condition offers, the first being the default.
fn ops(a: &About) -> &'static [&'static str] {
    match a {
        About::Question(QuestionKind::YesNo) => &["is"],
        About::Question(QuestionKind::Number) => &["is", "at_least", "at_most"],
        About::Question(_) => &["is", "is_not", "one_of"],
        About::Title => &["is", "is_not"],
        About::Power => &["edit", "view"],
        About::Person | About::Workshop => &["one_of"],
    }
}

fn op_key(op: &str) -> &'static str {
    match op {
        "is_not" => "aud-op-is-not",
        "one_of" => "aud-op-one-of",
        "at_least" => "aud-op-at-least",
        "at_most" => "aud-op-at-most",
        "edit" => "aud-op-edit",
        "view" => "aud-op-view",
        _ => "aud-op-is",
    }
}

/// A new condition: the first question, its first comparison, no answer yet.
fn new_condition(subjects: &Subjects) -> Condition {
    match subjects.questions.first() {
        Some(q) => Condition {
            on: "question".into(),
            key: q.key.clone(),
            op: ops(&About::Question(q.kind))[0].into(),
            value: Value::Null,
        },
        None => Condition {
            on: "title".into(),
            op: "is".into(),
            ..Default::default()
        },
    }
}

/// The answers a condition can compare with, as (value, label); the value is the JSON
/// answer written out.
fn answers(
    lang: Lang,
    c: &Condition,
    subjects: &Subjects,
    cat: &Catalogue,
) -> Vec<(String, String)> {
    let tag = lang.tag();
    match c.on.as_str() {
        "title" => subjects
            .titles
            .iter()
            .map(|ti| {
                (
                    ti.id.clone(),
                    title_name(lang, ti.builtin.as_deref(), &ti.name),
                )
            })
            .collect(),
        "person" => subjects
            .people
            .iter()
            .map(|p| {
                let label = match &p.username {
                    Some(u) => format!(
                        "{}\n{}",
                        p.name,
                        crate::screens::contacts::ltr(&format!("@{u}"))
                    ),
                    None => p.name.clone(),
                };
                (p.id.clone(), label)
            })
            .collect(),
        "workshop" => std::iter::once(("any".to_string(), t(lang, "aud-any-workshop", None)))
            .chain(
                subjects
                    .workshops
                    .iter()
                    .map(|w| (w.id.clone(), w.name.clone())),
            )
            .collect(),
        "power" => cat
            .powers
            .iter()
            .map(|p| (p.key.clone(), p.name.pick(tag).to_string()))
            .collect(),
        _ => match subjects.questions.iter().find(|q| q.key == c.key) {
            Some(q) if q.kind == QuestionKind::YesNo => vec![
                ("true".into(), t(lang, "aud-yes", None)),
                ("false".into(), t(lang, "aud-no", None)),
            ],
            Some(q) => q
                .options
                .iter()
                .map(|o| (o.value.clone(), o.words.get(tag).to_string()))
                .collect(),
            None => Vec::new(),
        },
    }
}

/// The answer as the menu holds it.
fn value_text(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        Value::Array(a) => a.iter().map(value_text).collect::<Vec<_>>().join(MANY_SEP),
        other => other.to_string(),
    }
}

/// The menu's answer back as JSON for this condition.
fn value_json(c: &Condition, subjects: &Subjects, text: &str) -> Value {
    if text.is_empty() {
        return Value::Null;
    }
    let yes_no = c.on == "question"
        && subjects
            .questions
            .iter()
            .any(|q| q.key == c.key && q.kind == QuestionKind::YesNo);
    if yes_no {
        return Value::Bool(text == "true");
    }
    if c.op == "one_of" {
        return Value::Array(split_many(text).into_iter().map(Value::String).collect());
    }
    Value::String(text.to_string())
}

/// How the answer reads on its button.
fn value_label(lang: Lang, c: &Condition, subjects: &Subjects, cat: &Catalogue) -> String {
    if let Value::Number(n) = &c.value {
        return n.to_string();
    }
    if c.on == "person" {
        let n = split_many(&value_text(&c.value)).len();
        if n == 0 {
            return String::new();
        }
        let mut a = FluentArgs::new();
        a.set("n", n);
        return t(lang, "aud-people", Some(&a));
    }
    let all = answers(lang, c, subjects, cat);
    let name = |v: &str| {
        all.iter()
            .find(|(k, _)| k == v)
            .map(|(_, l)| l.clone())
            .unwrap_or_else(|| v.to_string())
    };
    split_many(&value_text(&c.value))
        .iter()
        .map(|v| name(v))
        .collect::<Vec<_>>()
        .join(", ")
}

/// "first", "second"… for the unfinished condition's message.
fn nth(lang: Lang, n: usize) -> String {
    let key = format!("aud-nth-{n}");
    let word = t(lang, &key, None);
    if word == key {
        let mut a = FluentArgs::new();
        a.set("n", n);
        t(lang, "aud-nth-other", Some(&a))
    } else {
        word
    }
}

/// The first unfinished condition, counted over the parts that use conditions.
pub fn unfinished(rule: &AudienceRule) -> Option<usize> {
    let mut n = 0;
    for side in [Side::See, Side::Apply] {
        let p = part_of(rule, side);
        if p.mode != "conditions" {
            continue;
        }
        for c in p.groups.iter().flatten() {
            n += 1;
            if !c.ready() {
                return Some(n);
            }
        }
    }
    None
}

#[allow(clippy::too_many_arguments)]
/// One dropdown of a condition: its words and a chevron; picking writes back through
/// `set` when the menu closes, so a menu where several can be picked stays open.
fn part_menu(
    title: String,
    shown: String,
    muted: bool,
    options: Vec<(String, String)>,
    current: String,
    many: bool,
    phone: bool,
    people: bool,
    set: impl Fn(String) + Copy + Send + Sync + 'static,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let search =
        people.then(|| Signal::derive(move || t(ui.lang.get(), "aud-search-people", None)));
    let picked_line = people.then(|| {
        Callback::new(move |n: usize| {
            let mut a = FluentArgs::new();
            a.set("n", n);
            t(ui.lang.get_untracked(), "aud-picked", Some(&a))
        })
    });
    let open = RwSignal::new(false);
    let value = RwSignal::new(current.clone());
    Effect::new(move |was: Option<bool>| {
        let now = open.get();
        if was == Some(true) && !now {
            let v = value.get_untracked();
            if v != current {
                set(v);
            }
        }
        now
    });
    view! {
        <div class="menu-anchor">
            <button type="button" class="aud-part t-label" class:aud-part-muted=muted
                aria-haspopup="listbox" aria-expanded=move || if open.get() { "true" } else { "false" }
                aria-label=title.clone()
                on:click=move |_| open.update(|o| *o = !*o)>
                {(!shown.is_empty()).then(|| view! { <span>{shown}</span> })}
                <IconView icon=Icon::ChevronDown size=16 />
            </button>
            {match (search, picked_line) {
                (Some(s), Some(p)) => view! {
                    <ChoiceMenu title=title options=options value=value open=open phone=phone many=many
                        search=s picked_line=p />
                }.into_any(),
                _ => view! {
                    <ChoiceMenu title=title options=options value=value open=open phone=phone many=many />
                }.into_any(),
            }}
        </div>
    }
}

/// P1.14: the editor opened as a part of the workshop editor (453:198, phone 57:3724):
/// no name line and no column beside; the count in a box under the conditions, then Save.
#[derive(Clone, Copy)]
pub struct AudiencePane {
    pub on_save: Callback<()>,
    pub saving: Signal<bool>,
    pub can_edit: bool,
    /// Nothing is applied for there: only who sees it is asked.
    pub only_see: Option<OnlySee>,
}

/// Where only who sees something is asked.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OnlySee {
    /// Of a whole list.
    List,
    /// Of one thing in it, which can also follow the list (`same`).
    One,
    /// Of a page visitors can read too (the achievements).
    Anyone,
}

#[component]
pub fn AudienceEditor(
    /// What the audience is for ("Embedded Systems").
    #[prop(into)]
    name: Signal<String>,
    rule: RwSignal<AudienceRule>,
    #[prop(into)] subjects: Signal<Subjects>,
    #[prop(into)] catalogue: Signal<Catalogue>,
    /// "Matches today", once counted.
    #[prop(into)]
    count: Signal<Option<AudienceCount>>,
    /// The last save failed, with its code.
    #[prop(into)]
    failed: Signal<Option<String>>,
    phone: bool,
    #[prop(optional)] on_back: Option<Callback<()>>,
    #[prop(optional)] pane: Option<AudiencePane>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let in_pane = pane.is_some();
    let only_see = pane.and_then(|p| p.only_see);
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));

    let edit = move |f: Box<dyn FnOnce(&mut AudienceRule)>| rule.update(|r| f(r));

    let condition_row = move |side: Side, gi: usize, ci: usize, c: Condition| {
        let lang = ui.lang.get_untracked();
        let subs = subjects.get_untracked();
        let cat = catalogue.get_untracked();
        let lead = match (gi, ci, side) {
            (0, 0, Side::See) => t(lang, "aud-see-where", None),
            (0, 0, Side::Apply) => t(lang, "aud-apply-where", None),
            (_, 0, _) => String::new(),
            _ => t(lang, "aud-and", None),
        };
        let a = about(&c, &subs);
        // What it is about.
        let mut whats: Vec<(String, String)> = subs
            .questions
            .iter()
            .map(|q| (format!("q:{}", q.key), q.label.get(lang.tag()).to_string()))
            .collect();
        whats.push(("title".into(), t(lang, "aud-title", None)));
        whats.push(("power".into(), t(lang, "aud-power", None)));
        whats.push(("person".into(), t(lang, "aud-person", None)));
        whats.push(("workshop".into(), t(lang, "aud-workshop", None)));
        let what_now = if c.on == "question" {
            format!("q:{}", c.key)
        } else {
            c.on.clone()
        };
        let what_label = whats
            .iter()
            .find(|(k, _)| *k == what_now)
            .map(|(_, l)| l.clone())
            .unwrap_or_default();
        let subs_w = StoredValue::new(subs.clone());
        let set_what = move |v: String| {
            let subs = subs_w.get_value();
            let mut n = Condition::default();
            if let Some(key) = v.strip_prefix("q:") {
                if let Some(q) = subs.questions.iter().find(|q| q.key == key) {
                    n.on = "question".into();
                    n.key = q.key.clone();
                    n.op = ops(&About::Question(q.kind))[0].into();
                }
            } else {
                n.on = v.clone();
                n.op = match v.as_str() {
                    "power" => "edit".into(),
                    "person" | "workshop" => "one_of".into(),
                    _ => "is".into(),
                };
            }
            edit(Box::new(move |r| {
                if let Some(slot) = part_mut(r, side)
                    .groups
                    .get_mut(gi)
                    .and_then(|g| g.get_mut(ci))
                {
                    *slot = n;
                }
            }));
        };
        // The comparison.
        let op_options: Vec<(String, String)> = a
            .as_ref()
            .map(|a| {
                ops(a)
                    .iter()
                    .map(|o| (o.to_string(), t(lang, op_key(o), None)))
                    .collect()
            })
            .unwrap_or_default();
        let set_op = move |v: String| {
            edit(Box::new(move |r| {
                if let Some(slot) = part_mut(r, side)
                    .groups
                    .get_mut(gi)
                    .and_then(|g| g.get_mut(ci))
                {
                    // "is one of" holds a list; the others one answer.
                    slot.value = match (v == "one_of", slot.value.take()) {
                        (true, Value::Array(a)) => Value::Array(a),
                        (true, Value::Null) => Value::Null,
                        (true, one) => json!([one]),
                        (false, Value::Array(a)) => a.into_iter().next().unwrap_or(Value::Null),
                        (false, one) => one,
                    };
                    slot.op = v;
                }
            }));
        };
        // The answer.
        let number = matches!(a, Some(About::Question(QuestionKind::Number)));
        let answer = if number {
            let current = value_text(&c.value);
            view! {
                <input class="aud-part aud-number t-label" type="number" inputmode="numeric"
                    aria-label=t(lang, "aud-answer", None) prop:value=current
                    on:change=move |ev| {
                        let v = event_target_value(&ev);
                        let n = v.trim().parse::<f64>().ok().and_then(serde_json::Number::from_f64);
                        edit(Box::new(move |r| {
                            if let Some(slot) = part_mut(r, side).groups.get_mut(gi).and_then(|g| g.get_mut(ci)) {
                                slot.value = n.map(Value::Number).unwrap_or(Value::Null);
                            }
                        }));
                    } />
            }
            .into_any()
        } else {
            let c2 = StoredValue::new(c.clone());
            let set_value = move |v: String| {
                let val = value_json(&c2.get_value(), &subs_w.get_value(), &v);
                edit(Box::new(move |r| {
                    if let Some(slot) = part_mut(r, side)
                        .groups
                        .get_mut(gi)
                        .and_then(|g| g.get_mut(ci))
                    {
                        slot.value = val;
                    }
                }));
            };
            part_menu(
                t(lang, "aud-answer", None),
                value_label(lang, &c, &subs, &cat),
                false,
                answers(lang, &c, &subs, &cat),
                value_text(&c.value),
                c.op == "one_of",
                phone,
                c.on == "person",
                set_value,
            )
            .into_any()
        };
        let remove = Callback::new(move |_| {
            edit(Box::new(move |r| {
                let groups = &mut part_mut(r, side).groups;
                if let Some(g) = groups.get_mut(gi) {
                    if ci < g.len() {
                        g.remove(ci);
                    }
                    if g.is_empty() {
                        groups.remove(gi);
                    }
                }
            }));
        });
        view! {
            // The lead ("Show to people where", "and") in the group's first column, the
            // condition in the second, so every condition of a group starts on one line.
            <div class="aud-condition">
                <span class="aud-lead t-label-regular">{lead}</span>
                <div class="aud-parts">
                    <div class="aud-bits">
                        {part_menu(t(lang, "aud-about", None), what_label, false, whats, what_now, false, phone, false, set_what)}
                        // "Accepted in" says it all: nothing to compare.
                        {(c.on != "workshop").then(|| part_menu(t(lang, "aud-compare", None), c.op.is_empty().then(String::new).unwrap_or_else(|| t(lang, op_key(&c.op), None)), true, op_options, c.op.clone(), false, phone, false, set_op))}
                        {answer}
                    </div>
                    <IconButton icon=Icon::Close label=tr("aud-remove") on_click=remove />
                </div>
            </div>
        }
    };

    let section = move |side: Side| {
        let lang = ui.lang.get();
        let r = rule.get();
        let p = part_of(&r, side).clone();
        let modes: &[(&str, &str)] = match (side, only_see) {
            (Side::See, Some(OnlySee::List)) => &[
                ("accounts", "aud-accounts"),
                ("members", "aud-members"),
                ("conditions", "aud-conditions"),
            ],
            (Side::See, Some(OnlySee::One)) => &[
                ("same", "aud-like-list"),
                ("accounts", "aud-accounts"),
                ("members", "aud-members"),
                ("conditions", "aud-conditions"),
            ],
            (Side::See, None | Some(OnlySee::Anyone)) => &[
                ("anyone", "aud-anyone"),
                ("accounts", "aud-accounts"),
                ("members", "aud-members"),
                ("conditions", "aud-conditions"),
            ],
            (Side::Apply, _) => &[
                ("same", "aud-same"),
                ("members", "aud-members"),
                ("conditions", "aud-conditions"),
            ],
        };
        let options = modes
            .iter()
            .map(|(m, k)| {
                let m = m.to_string();
                let on = p.mode == m;
                view! {
                    <button type="button" role="radio" class="aud-option t-label" class:aud-option-on=on
                        aria-checked=if on { "true" } else { "false" }
                        on:click=move |_| {
                            let m = m.clone();
                            let fresh = new_condition(&subjects.get_untracked());
                            edit(Box::new(move |r| {
                                let part = part_mut(r, side);
                                if m == "conditions" && part.groups.is_empty() {
                                    part.groups.push(vec![fresh]);
                                }
                                part.mode = m;
                            }));
                        }>
                        {t(lang, k, None)}
                    </button>
                }
            })
            .collect_view();
        let heading = match side {
            Side::See => "aud-see",
            Side::Apply => "aud-apply",
        };
        let boxes = (p.mode == "conditions").then(|| {
            let groups = p.groups.clone();
            let boxes = groups
                .into_iter()
                .enumerate()
                .map(|(gi, g)| {
                    let rows = g
                        .into_iter()
                        .enumerate()
                        .map(|(ci, c)| condition_row(side, gi, ci, c))
                        .collect_view();
                    view! {
                        {(gi > 0).then(|| view! { <p class="aud-or t-label">{t(lang, "aud-or", None)}</p> })}
                        <div class="aud-group">{rows}</div>
                    }
                })
                .collect_view();
            let fresh = move || new_condition(&subjects.get_untracked());
            view! {
                {boxes}
                <div class="aud-add">
                    <Button label=tr("aud-add-condition") kind=ButtonKind::Quiet on_click=Callback::new(move |_| {
                        let c = fresh();
                        edit(Box::new(move |r| {
                            let groups = &mut part_mut(r, side).groups;
                            match groups.last_mut() {
                                Some(g) => g.push(c),
                                None => groups.push(vec![c]),
                            }
                        }));
                    }) />
                    <Button label=tr("aud-add-group") kind=ButtonKind::Quiet on_click=Callback::new(move |_| {
                        let c = fresh();
                        edit(Box::new(move |r| part_mut(r, side).groups.push(vec![c])));
                    }) />
                </div>
            }
        });
        view! {
            {only_see.is_none().then(|| view! { <h2 class="aud-heading t-headline">{t(lang, heading, None)}</h2> })}
            <div class="aud-options" role="radiogroup" aria-label=t(lang, heading, None)>{options}</div>
            {boxes}
        }
    };

    let banner = move || {
        let lang = ui.lang.get();
        let text = match (failed.get(), unfinished(&rule.get())) {
            (_, Some(n)) => {
                let mut a = FluentArgs::new();
                a.set("nth", nth(lang, n));
                Some(t(lang, "aud-unfinished", Some(&a)))
            }
            (Some(code), None) => {
                let mut a = FluentArgs::new();
                a.set("code", code);
                // In the workshop editor it says what Basics says (453:2099).
                Some(t(
                    lang,
                    if in_pane && only_see.is_none() {
                        "wb-failed"
                    } else {
                        "aud-failed"
                    },
                    Some(&a),
                ))
            }
            _ => None,
        };
        text.map(|text| {
            view! {
                <p class="form-message form-message-error t-label-regular" role="alert">
                    <IconView icon=Icon::Alert size=18 />
                    <span>{text}</span>
                </p>
            }
        })
    };

    let matches = move || {
        let lang = ui.lang.get();
        let r = rule.get();
        let subs = subjects.get();
        count.get().map(|c| {
            let anyone = r.see.mode == "anyone";
            let mut a = FluentArgs::new();
            a.set("n", c.see);
            let see = if anyone {
                t(lang, "aud-count-anyone", None)
            } else if c.see == 0 {
                t(lang, "aud-count-nobody", None)
            } else {
                t(lang, "aud-count-see", Some(&a))
            };
            let mut b = FluentArgs::new();
            b.set("n", c.apply);
            let apply = if c.apply == 0 {
                t(lang, "aud-count-nobody-apply", None)
            } else if anyone {
                t(lang, "aud-count-apply-accounts", Some(&b))
            } else {
                t(lang, "aud-count-apply", Some(&b))
            };
            let why = if c.see == 0 && r.see.mode == "conditions" {
                Some(t(lang, "aud-why-nobody", None))
            } else {
                c.worst.as_ref().map(|w| {
                    let q = subs.questions.iter().find(|q| q.key == w.key);
                    let question = q
                        .map(|q| q.label.get(lang.tag()).to_string())
                        .unwrap_or_default();
                    let mut parts = Vec::new();
                    if w.failed > 0 {
                        let mut x = FluentArgs::new();
                        x.set("n", w.failed);
                        x.set("question", question.clone());
                        // A yes or no question names the other answer ("answered No").
                        let other = match (&w.value, q.map(|q| &q.kind)) {
                            (Value::Bool(b), Some(QuestionKind::YesNo)) if w.op == "is" => {
                                Some(t(lang, if *b { "aud-no" } else { "aud-yes" }, None))
                            }
                            _ => None,
                        };
                        match other {
                            Some(o) => {
                                x.set("answer", o);
                                parts.push(t(lang, "aud-why-answered", Some(&x)));
                            }
                            None => parts.push(t(lang, "aud-why-answer", Some(&x))),
                        }
                    }
                    if w.unanswered > 0 {
                        let mut x = FluentArgs::new();
                        x.set("n", w.unanswered);
                        x.set("question", question);
                        parts.push(t(
                            lang,
                            if w.failed > 0 {
                                "aud-why-unanswered"
                            } else {
                                "aud-why-unanswered-only"
                            },
                            Some(&x),
                        ));
                    }
                    parts.join(" ")
                })
            };
            view! {
                <p class="aud-big t-title">{see}</p>
                <p class="aud-apply-count t-body">{apply}</p>
                {why.map(|w| view! { <p class="aud-why t-caption">{w}</p> })}
            }
        })
    };

    // P1.14's box: "161 people can see it, 118 can apply", counted now (453:198); nobody
    // matches says why (453:1535).
    let count_box = move || {
        let lang = ui.lang.get();
        let r = rule.get();
        count.get().filter(|_| r.see.mode != "same").map(|c| {
            let (big, small) = if r.see.mode == "anyone" {
                (
                    t(lang, "aud-count-anyone", None),
                    t(lang, "aud-pane-counted", None),
                )
            } else if c.see == 0 {
                (
                    t(lang, "aud-count-nobody", None),
                    if r.see.mode == "conditions" {
                        t(lang, "aud-why-nobody", None)
                    } else {
                        t(lang, "aud-pane-counted", None)
                    },
                )
            } else {
                let mut a = FluentArgs::new();
                a.set("n", c.see);
                a.set("see", c.see);
                a.set("apply", c.apply);
                let key = if only_see.is_some() {
                    "aud-count-see"
                } else {
                    "aud-pane-count"
                };
                (t(lang, key, Some(&a)), t(lang, "aud-pane-counted", None))
            };
            view! {
                <div class="aud-box" role="status">
                    <p class="t-body-strong">{big}</p>
                    <p class="t-caption aud-box-note">{small}</p>
                </div>
            }
        })
    };
    let save = move || {
        pane.filter(|p| p.can_edit).map(|p| {
            view! {
                <div class:wb-save=!phone class:wb-bar=phone>
                    <Button label=tr("wb-save") busy=p.saving on_click=p.on_save />
                </div>
            }
        })
    };
    let title = tr(if only_see.is_some() {
        "aud-see"
    } else {
        "aud-title-page"
    });
    // On PC the components' page has its Back beside its title, as their list does.
    let beside = !phone && only_see.is_some();
    let mut back = on_back.map(|cb| {
        view! {
            <nav class="qe-nav" class:aud-back=beside><IconButton icon=Icon::Back label=tr("go-back") on_click=Callback::new(move |_| cb.run(())) /></nav>
        }
    });
    view! {
        <div class="aud" class:aud-phone=phone class:aud-in-pane=in_pane>
            <div class="aud-editor">
                {(!beside).then(|| back.take())}
                <div class="aud-column">
                    {if beside {
                        view! { <header class="cp-top">{back}<h1 class="t-large-title lg-title">{title}</h1></header> }.into_any()
                    } else {
                        view! { <h1 class="t-large-title">{title}</h1> }.into_any()
                    }}
                    {(!in_pane || matches!(only_see, Some(OnlySee::One | OnlySee::Anyone))).then(|| view! { <p class="aud-name t-body">{name}</p> })}
                    {banner}
                    {move || section(Side::See)}
                    {only_see.is_none().then_some(move || section(Side::Apply))}
                    {in_pane.then_some(count_box)}
                    {(!phone).then_some(save)}
                </div>
            </div>
            {(!in_pane).then(|| view! {
                <aside class="aud-count">
                    <p class="aud-today t-label">{tr("aud-today")}</p>
                    {matches}
                </aside>
            })}
            {phone.then_some(save)}
        </div>
    }
}

/// Figma's Embedded Systems sample: (subjects, rule, count), for the debug pages.
#[cfg(debug_assertions)]
pub fn sample(nobody: bool) -> (Subjects, AudienceRule, AudienceCount) {
    sample_with(nobody, false)
}

#[cfg(debug_assertions)]
fn sample_with(nobody: bool, unfinished: bool) -> (Subjects, AudienceRule, AudienceCount) {
    use wameedh_supa::audience::Worst;
    let subjects: Subjects = serde_json::from_value(json!({
        "questions": [
            { "key": "igee_student", "kind": "yes_no",
              "label": { "en": "Are you an IGEE student?", "fr": "Es-tu étudiant à l’IGEE ?", "ar": "هل أنت طالب في IGEE؟" } },
            { "key": "level", "kind": "dropdown", "label": { "en": "Level", "fr": "Niveau", "ar": "المستوى" },
              "options": [
                { "value": "L1", "en": "L1" }, { "value": "L2", "en": "L2" }, { "value": "L3", "en": "L3" },
                { "value": "M1", "en": "M1" }, { "value": "M2", "en": "M2" } ] }
        ],
        "titles": [
            { "id": "t-mentor", "name": "Mentor", "builtin": "mentor" },
            { "id": "t-member", "name": "Member", "builtin": "member" }
        ],
        "people": [
            { "id": "p1", "name": "Amina Belkacem", "username": "amina.bk" },
            { "id": "p2", "name": "Ayoub Bensalem", "username": "ayoub.b" },
            { "id": "p3", "name": "Lina Kaci", "username": "lina.k" },
            { "id": "p4", "name": "Mahdi Haddad", "username": "mahdi.h" },
            { "id": "p5", "name": "Yacine Hamdi", "username": "yacine.h" }
        ],
        "workshops": [ { "id": "w1", "name": "Embedded Systems" }, { "id": "w2", "name": "PCB design" } ]
    }))
    .unwrap_or_default();
    let mentor = if unfinished {
        Value::Null
    } else {
        json!("t-mentor")
    };
    let rule = AudienceRule {
        see: Part {
            mode: "conditions".into(),
            groups: vec![
                vec![Condition {
                    on: "question".into(),
                    key: "igee_student".into(),
                    op: "is".into(),
                    value: json!(true),
                }],
                vec![Condition {
                    on: "title".into(),
                    key: String::new(),
                    op: "is".into(),
                    value: mentor,
                }],
            ],
        },
        apply: Part {
            mode: "conditions".into(),
            groups: vec![vec![Condition {
                on: "question".into(),
                key: "level".into(),
                op: "one_of".into(),
                value: json!(["L2", "L3"]),
            }]],
        },
    };
    let count = if nobody {
        AudienceCount {
            see: 0,
            apply: 0,
            worst: None,
        }
    } else {
        AudienceCount {
            see: 161,
            apply: 118,
            worst: Some(Worst {
                key: "igee_student".into(),
                op: "is".into(),
                value: json!(true),
                failed: 53,
                unanswered: 9,
            }),
        }
    };
    (subjects, rule, count)
}

/// Debug page: `#aud-{full,nobody,unfinished,error,picked}`, Figma's Embedded Systems: IGEE
/// students or mentors see it, L2 and L3 apply; 161 see it, 118 apply.
#[cfg(debug_assertions)]
#[component]
pub fn AudiencePreview(state: String) -> impl IntoView {
    use crate::screens::shell::{PcShell, Tool, use_pc};

    let (subjects, mut rule, mut count) = sample_with(state == "nobody", state == "unfinished");
    // 851:162790: accounts see it, 24 picked people apply, the menu open.
    if state == "picked" {
        let mut ids: Vec<Value> = ["p1", "p2", "p3", "p4"].iter().map(|x| json!(x)).collect();
        ids.extend((5..25).map(|i| json!(format!("x{i}"))));
        rule.see = Part {
            mode: "accounts".into(),
            groups: Vec::new(),
        };
        rule.apply.groups = vec![vec![Condition {
            on: "person".into(),
            key: String::new(),
            op: "one_of".into(),
            value: Value::Array(ids),
        }]];
        count = AudienceCount {
            see: 212,
            apply: 24,
            worst: None,
        };
        request_animation_frame(|| {
            if let Some(b) = document()
                .query_selector_all(".aud-condition .aud-part")
                .ok()
                .and_then(|l| l.item(2))
                .and_then(|n| wasm_bindgen::JsCast::dyn_into::<web_sys::HtmlElement>(n).ok())
            {
                b.click();
            }
        });
    }
    let rule = RwSignal::new(rule);
    let failed = (state == "error").then(|| "D-500".to_string());
    let ui = expect_context::<Ui>();
    let name = Signal::derive(move || {
        match ui.lang.get() {
            Lang::Ar => "الأنظمة المدمجة",
            Lang::Fr => "Systèmes embarqués",
            _ => "Embedded Systems",
        }
        .to_string()
    });
    let screen = move |phone: bool| {
        view! {
            <AudienceEditor name=name rule=rule subjects=subjects.clone() catalogue=Catalogue::default()
                count=Some(count.clone()) failed=failed.clone() phone=phone
                on_back=Callback::new(|_| ()) />
        }
    };
    let screen = StoredValue::new(screen);
    let pc = use_pc();
    view! {
        <Show when=move || pc.get() fallback=move || screen.with_value(|s| s(true))>
            <PcShell expanded=RwSignal::new(true)
                tools=Signal::stored(vec![Tool::People, Tool::WorkshopManagement, Tool::CheckIn, Tool::Media, Tool::Logistics])
                selected=RwSignal::new("workshop-management")>
                {screen.with_value(|s| s(false))}
            </PcShell>
        </Show>
    }
}
