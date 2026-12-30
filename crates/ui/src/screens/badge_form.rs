//! A badge being written (P8.01, 316:52955 to 316:55994): its name, its mark, the text on
//! hover, and how people get it.

use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::badges::{Badge, Named, Rule};

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, ChoiceGroup, ChoiceOption, IconButton, ListCard, ListRow, RowEnd, Select,
    SelectOption, TextField,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::badge_words::{BadgeMark, ICONS, about, name};
use crate::screens::certificates_confirm::{with, with_n};

/// The most a mark may weigh, as the app counts a megabyte.
pub const LIMIT: f64 = 2_000_000.0;
const WHENS: [&str; 6] = [
    "scan",
    "check_in",
    "certificate",
    "helped",
    "ticket",
    "handed_in",
];
/// How often: times, and whether within one club year.
const OFTEN: [(u32, bool); 11] = [
    (1, false),
    (2, false),
    (3, false),
    (5, false),
    (10, false),
    (20, false),
    (50, false),
    (3, true),
    (5, true),
    (10, true),
    (20, true),
];

/// One condition as it is picked.
#[derive(Clone, Copy)]
pub struct Condition {
    key: u32,
    pub when: RwSignal<String>,
    pub at: RwSignal<String>,
    /// "10|year".
    pub often: RwSignal<String>,
}

fn often(times: u32, year: bool) -> String {
    format!("{times}{}", if year { "|year" } else { "" })
}

impl Condition {
    fn new(key: u32, r: &Rule) -> Self {
        Self {
            key,
            when: RwSignal::new(r.when.clone()),
            at: RwSignal::new(r.at.clone()),
            often: RwSignal::new(often(r.times, r.year)),
        }
    }

    pub fn written(&self) -> Rule {
        let when = self.when.get_untracked();
        let o = self.often.get_untracked();
        Rule {
            // A ticket isn't at a workshop.
            at: if when == "ticket" {
                "any".into()
            } else {
                self.at.get_untracked()
            },
            when,
            times: o.trim_end_matches("|year").parse().unwrap_or(1),
            year: o.ends_with("|year"),
            place: None,
        }
    }
}

/// The conditions of a rule, all of them met.
#[derive(Clone, Copy)]
pub struct Conditions {
    pub list: RwSignal<Vec<Condition>>,
    next: StoredValue<u32>,
    /// The page's owner: a condition is made in a button's click, and would go with that button.
    owner: StoredValue<Option<Owner>>,
}

impl Conditions {
    pub fn new() -> Self {
        let it = Self {
            list: RwSignal::new(Vec::new()),
            next: StoredValue::new(0),
            owner: StoredValue::new(Owner::current()),
        };
        it.fill(&[]);
        it
    }

    pub fn fill(&self, rules: &[Rule]) {
        self.list.set(Vec::new());
        if rules.is_empty() {
            self.add(&Rule {
                when: "scan".into(),
                at: "workshop".into(),
                ..Rule::default()
            });
        }
        for r in rules {
            self.add(r);
        }
    }

    fn add(&self, r: &Rule) {
        let key = self
            .next
            .try_update_value(|n| {
                *n += 1;
                *n
            })
            .unwrap_or(0);
        let made = match self.owner.get_value() {
            Some(o) => o.with(|| Condition::new(key, r)),
            None => Condition::new(key, r),
        };
        self.list.update(|l| l.push(made));
    }

    pub fn written(&self) -> Vec<Rule> {
        self.list
            .with_untracked(|l| l.iter().map(Condition::written).collect())
    }
}

/// How the picture goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Sending {
    No,
    Going(u8),
    /// Its code: F-413, F-415, or what stopped it.
    Failed(String),
}

#[derive(Clone, Copy)]
pub struct BadgeForm {
    pub open: RwSignal<bool>,
    /// The one being changed; none for a new one.
    pub was: RwSignal<Option<Badge>>,
    pub name: RwSignal<String>,
    /// "icon" or "image".
    pub mark: RwSignal<String>,
    pub icon: RwSignal<String>,
    pub picture: RwSignal<Option<String>>,
    /// "roboko-final.png", with its size while it is being sent or was refused.
    pub file: RwSignal<String>,
    /// The file chosen, as it is on this device.
    pub local: RwSignal<Option<String>>,
    pub sending: RwSignal<Sending>,
    /// Changes with every file chosen: one that comes back late is let go.
    pub turn: StoredValue<u32>,
    pub about: RwSignal<String>,
    pub early: RwSignal<bool>,
    /// "rule" or "hand".
    pub how: RwSignal<String>,
    pub conditions: Conditions,
    pub silent: RwSignal<bool>,
    pub no_name: RwSignal<bool>,
    pub no_image: RwSignal<bool>,
    pub saving: RwSignal<bool>,
    pub failed: RwSignal<Option<String>>,
}

impl BadgeForm {
    pub fn new() -> Self {
        Self {
            open: RwSignal::new(false),
            was: RwSignal::new(None),
            name: RwSignal::new(String::new()),
            mark: RwSignal::new("icon".into()),
            icon: RwSignal::new("bulb".into()),
            picture: RwSignal::new(None),
            file: RwSignal::new(String::new()),
            local: RwSignal::new(None),
            sending: RwSignal::new(Sending::No),
            turn: StoredValue::new(0),
            about: RwSignal::new(String::new()),
            early: RwSignal::new(false),
            how: RwSignal::new("rule".into()),
            conditions: Conditions::new(),
            silent: RwSignal::new(false),
            no_name: RwSignal::new(false),
            no_image: RwSignal::new(false),
            saving: RwSignal::new(false),
            failed: RwSignal::new(None),
        }
    }

    /// Opens it on a badge, or empty for a new one.
    pub fn fill(&self, lang: Lang, b: Option<&Badge>) {
        let fresh = Badge {
            icon: "bulb".into(),
            early: true,
            ..Badge::default()
        };
        let x = b.unwrap_or(&fresh);
        self.name.set(name(lang, x.builtin.as_deref(), &x.name));
        self.mark
            .set(if x.picture.is_some() { "image" } else { "icon" }.into());
        self.icon.set(x.icon.clone());
        self.picture.set(x.picture.clone());
        self.file.set(x.file.clone().unwrap_or_default());
        self.local.set(None);
        self.sending.set(Sending::No);
        self.turn.update_value(|n| *n += 1);
        self.about
            .set(about(lang, x.builtin.as_deref(), x.about.as_deref()).unwrap_or_default());
        self.early.set(x.early);
        self.how.set(if x.by_hand { "hand" } else { "rule" }.into());
        self.conditions.fill(&x.rules);
        self.silent.set(x.silent);
        self.no_name.set(false);
        self.no_image.set(false);
        self.saving.set(false);
        self.failed.set(None);
        self.was.set(b.cloned());
        self.open.set(true);
    }

    pub fn close(&self) {
        self.turn.update_value(|n| *n += 1);
        self.open.set(false);
    }

    /// What is saved; none while something is missing, which then says so.
    pub fn written(&self, lang: Lang) -> Option<Badge> {
        let typed = self.name.with_untracked(|n| n.trim().to_string());
        let image = self.mark.with_untracked(|m| m == "image");
        let picture = self.picture.get_untracked().filter(|_| image);
        self.no_name.set(typed.is_empty());
        self.no_image
            .set(image && picture.is_none() && self.sending.get_untracked() == Sending::No);
        if typed.is_empty() || (image && picture.is_none()) {
            return None;
        }
        let says = self.about.with_untracked(|a| a.trim().to_string());
        let mut b = Badge {
            name: typed,
            icon: self.icon.get_untracked(),
            picture,
            about: (!says.is_empty()).then_some(says),
            early: self.early.get_untracked(),
            by_hand: self.how.with_untracked(|h| h == "hand"),
            silent: self.silent.get_untracked(),
            ..Badge::default()
        };
        if !b.by_hand {
            b.rules = self.conditions.written();
        }
        if let Some(was) = self.was.get_untracked() {
            // One the app came with, not renamed, stays in three languages.
            if b.name == name(lang, was.builtin.as_deref(), &was.name)
                && b.about == about(lang, was.builtin.as_deref(), was.about.as_deref())
            {
                b.name = was.name;
                b.about = was.about;
            }
            b.id = was.id;
        }
        Some(b)
    }
}

impl Default for Conditions {
    fn default() -> Self {
        Self::new()
    }
}

impl Default for BadgeForm {
    fn default() -> Self {
        Self::new()
    }
}

/// "9 MB", "340 KB" in the reader's language.
pub fn weight(lang: Lang, bytes: f64) -> String {
    let (mb, kb) = match lang {
        Lang::En => ("MB", "KB"),
        Lang::Fr => ("Mo", "Ko"),
        Lang::Ar => ("ميغابايت", "كيلوبايت"),
    };
    if bytes >= 1_000_000.0 {
        let n = (bytes / 100_000.0).round() / 10.0;
        let n = n.to_string();
        let n = if lang == Lang::Fr {
            n.replace('.', ",")
        } else {
            n
        };
        format!("{n} {mb}")
    } else {
        format!("{} {kb}", (bytes / 1000.0).ceil().max(1.0))
    }
}

/// When, at, at least: one row each, all of them met.
#[component]
pub fn ConditionRows(
    conditions: Conditions,
    #[prop(into)] workshops: Signal<Vec<Named>>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let whens = Signal::derive(move || {
        let lang = ui.lang.get();
        WHENS
            .map(|k| SelectOption {
                value: k.into(),
                label: t(lang, &format!("bdg-when-{k}"), None),
            })
            .to_vec()
    });
    let places = Signal::derive(move || {
        let lang = ui.lang.get();
        let mut all = vec![
            SelectOption {
                value: "any".into(),
                label: t(lang, "bdg-at-any", None),
            },
            SelectOption {
                value: "workshop".into(),
                label: t(lang, "bdg-at-workshop", None),
            },
        ];
        all.extend(workshops.get().into_iter().map(|w| SelectOption {
            value: w.id,
            label: w.name,
        }));
        all
    });
    let row = move |c: Condition| {
        let kept = c.often.get_untracked();
        let oftens = Signal::derive(move || {
            let lang = ui.lang.get();
            let mut all: Vec<(u32, bool)> = OFTEN.to_vec();
            let had = (
                kept.trim_end_matches("|year").parse().unwrap_or(1),
                kept.ends_with("|year"),
            );
            // Another number, set before, stays among the choices.
            if !all.contains(&had) {
                all.push(had);
            }
            all.into_iter()
                .map(|(n, year)| SelectOption {
                    value: often(n, year),
                    label: with_n(
                        lang,
                        if year { "bdg-times-year" } else { "bdg-times" },
                        n as usize,
                    ),
                })
                .collect::<Vec<_>>()
        });
        view! {
            <div class="bdg-condition">
                <Select label=tr("bdg-when") options=whens value=c.when />
                <Show when=move || c.when.with(|w| w != "ticket")>
                    <Select label=tr("bdg-at") options=places value=c.at />
                </Show>
                <Select label=tr("bdg-least") options=oftens value=c.often />
                <Show when=move || conditions.list.with(|l| l.len() > 1)>
                    <IconButton icon=Icon::Close label=tr("bdg-remove-condition")
                        on_click=Callback::new(move |()| conditions.list.update(|l| l.retain(|x| x.key != c.key))) />
                </Show>
            </div>
        }
    };
    view! {
        <For each=move || conditions.list.get() key=|c| c.key children=row />
        <Show when=move || conditions.list.with(|l| l.len() < 5)>
            <div class="bdg-wide">
                <Button label=tr("bdg-add-condition") kind=ButtonKind::Secondary
                    on_click=Callback::new(move |()| conditions.add(&Rule::default())) />
            </div>
        </Show>
    }
}

/// The form itself, under the page's choices.
#[component]
pub fn BadgeEditor(
    form: BadgeForm,
    #[prop(into)] workshops: Signal<Vec<Named>>,
    #[prop(into)] offline: Signal<bool>,
    on_file: Callback<web_sys::File>,
    on_save: Callback<()>,
    /// Who has it, and giving it by hand.
    on_give: Callback<()>,
    on_delete: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let two = move |pairs: [(&'static str, &'static str); 2]| {
        Signal::derive(move || {
            let lang = ui.lang.get();
            pairs
                .map(|(value, key)| ChoiceOption {
                    value: value.into(),
                    label: t(lang, key, None),
                })
                .to_vec()
        })
    };
    let marks = two([("icon", "bdg-mark-icon"), ("image", "bdg-mark-image")]);
    let hows = two([("rule", "bdg-by-rule"), ("hand", "bdg-by-hand")]);
    let head = move || {
        let lang = ui.lang.get();
        form.was.with(|w| match w {
            Some(b) => name(lang, b.builtin.as_deref(), &b.name),
            None => t(lang, "bdg-new", None),
        })
    };
    let input = NodeRef::<leptos::html::Input>::new();
    let choose = Callback::new(move |()| {
        if let Some(i) = input.get_untracked() {
            i.click();
        }
    });
    let picked = move |_| {
        let Some(i) = input.get_untracked() else {
            return;
        };
        let file = i.files().and_then(|f| f.get(0));
        // The same file can be chosen again.
        i.set_value("");
        if let Some(f) = file {
            on_file.run(f);
        }
    };
    let icons = move || {
        let lang = ui.lang.get();
        ICONS
            .iter()
            .map(|(k, i)| {
                let on = move || form.icon.with(|x| x == k);
                view! {
                    <button type="button" role="radio" class="bdg-icon" class:bdg-icon-on=on
                        aria-checked=move || if on() { "true" } else { "false" }
                        aria-label=t(lang, &format!("bdg-icon-{k}"), None) on:click=move |_| form.icon.set((*k).into())>
                        <IconView icon=*i size=20 />
                    </button>
                }
            })
            .collect_view()
    };
    let has_file = Signal::derive(move || {
        form.picture.with(Option::is_some) || form.sending.with(|s| *s != Sending::No)
    });
    let image_says = move || {
        let lang = ui.lang.get();
        match form.sending.get() {
            Sending::Going(n) => with_n(lang, "bdg-image-sending", n as usize),
            Sending::Failed(c) if c == "F-413" => t(lang, "bdg-image-big", None),
            Sending::Failed(c) if c == "F-415" => t(lang, "bdg-image-wrong", None),
            Sending::Failed(c) => with(lang, "bdg-image-failed", &[("code", c)]),
            Sending::No if form.no_image.get() => t(lang, "bdg-image-none", None),
            Sending::No => t(lang, "bdg-image-kinds", None),
        }
    };
    let wrong = move || {
        form.sending.with(|s| matches!(s, Sending::Failed(_)))
            || (form.no_image.get() && !has_file.get())
    };
    let image = move || {
        view! {
            <div class="bdg-image">
                {move || match form.local.get() {
                    Some(u) => view! { <span class="bdg-mark bdg-mark-big" aria-hidden="true"><img src=u alt="" /></span> }.into_any(),
                    None if form.picture.with(Option::is_some) => view! { <BadgeMark icon="bulb".to_string() picture=form.picture size=64 /> }.into_any(),
                    None => ().into_any(),
                }}
                <span class="bdg-text">
                    {move || Some(form.file.get()).filter(|f| !f.is_empty()).map(|f| view! { <span class="t-body-strong" dir="auto">{f}</span> })}
                    <span class="t-caption" class:bdg-wrong=wrong role="status">{image_says}</span>
                </span>
                {move || {
                    let label = if has_file.get() { tr("bdg-replace") } else { tr("bdg-choose") };
                    view! { <Button label=label kind=ButtonKind::Secondary disabled=offline on_click=choose /> }
                }}
            </div>
        }
    };
    let rule = move || {
        view! {
            <ConditionRows conditions=form.conditions workshops=workshops />
            <ListCard>
                <ListRow title=tr("bdg-silent") caption=tr("bdg-silent-body") end=RowEnd::Switch(form.silent) />
            </ListCard>
        }
    };
    let had = Signal::derive(move || form.was.with(|w| w.as_ref().map(|b| b.people)));
    view! {
        <section class="bdg-form">
            {move || form.failed.get().map(|code| view! {
                <p class="form-message form-message-error t-label-regular" role="alert">
                    <IconView icon=Icon::Alert size=18 /><span>{with(ui.lang.get(), "posts-not-saved", &[("code", code)])}</span>
                </p>
            })}
            <h2 class="t-title" dir="auto">{head}</h2>
            <TextField label=tr("bdg-name") value=form.name autocomplete="off"
                error=Signal::derive(move || (form.no_name.get() && form.name.with(|n| n.trim().is_empty())).then(|| t(ui.lang.get(), "bdg-name-none", None))) />
            <div class="choice-inline"><ChoiceGroup label=tr("bdg-mark") options=marks value=form.mark /></div>
            <input type="file" hidden accept="image/png,image/jpeg,image/svg+xml,.svg" node_ref=input on:change=picked />
            <Show when=move || form.mark.with(|m| m == "icon") fallback=image>
                <div class="bdg-icons" role="radiogroup" aria-label=tr("bdg-mark-icon")>{icons}</div>
            </Show>
            <TextField label=tr("bdg-about") value=form.about autocomplete="off"
                helper=Signal::derive(move || if form.about.with(|a| a.trim().is_empty()) { t(ui.lang.get(), "bdg-about-help", None) } else { String::new() }) />
            <ListCard>
                <ListRow title=tr("bdg-early") caption=tr("bdg-early-body") end=RowEnd::Switch(form.early) />
            </ListCard>
            <div class="choice-inline"><ChoiceGroup label=tr("bdg-how") options=hows value=form.how /></div>
            <Show when=move || form.how.with(|h| h == "rule")>{rule()}</Show>
            {move || had.get().map(|n| view! {
                <ListCard>
                    <ListRow title=tr("bdg-give-this") caption=with_n(ui.lang.get(), "bdg-people", n as usize)
                        end=RowEnd::Chevron on_click=on_give />
                </ListCard>
            })}
            <div class="ct-form-end bdg-end">
                {move || (had.get() == Some(0)).then(|| view! {
                    <span class="bdg-delete"><Button label=tr("bdg-delete") kind=ButtonKind::Destructive disabled=offline on_click=on_delete /></span>
                })}
                <Button label=tr("profile-cancel") kind=ButtonKind::Quiet disabled=form.saving on_click=Callback::new(move |()| form.close()) />
                <Button label=tr("plog-save") busy=form.saving
                    disabled=Signal::derive(move || offline.get() || form.sending.with(|s| matches!(s, Sending::Going(_)))) on_click=on_save />
            </div>
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The row that was pressed goes when the form opens; its badge's rules stay (30 Dec: the
    /// form stopped the app).
    #[test]
    fn a_rule_outlives_the_button_that_opened_it() {
        let page = Owner::new();
        let conditions = page.with(Conditions::new);
        let row = page.with(Owner::new);
        row.with(|| {
            conditions.fill(&[Rule {
                when: "check_in".into(),
                at: "any".into(),
                times: 10,
                year: true,
                ..Rule::default()
            }]);
        });
        row.cleanup();
        assert_eq!(conditions.written()[0].times, 10);
    }

    #[test]
    fn a_file_says_what_it_weighs() {
        assert_eq!(weight(Lang::En, 9_000_000.0), "9 MB");
        assert_eq!(weight(Lang::Fr, 2_340_000.0), "2,3 Mo");
        assert_eq!(weight(Lang::En, 340_200.0), "341 KB");
    }

    #[test]
    fn one_the_app_came_with_stays_in_three_languages() {
        let owner = Owner::new();
        owner.set();
        let form = BadgeForm::new();
        let came = Badge {
            id: "b".into(),
            name: "Came to a workshop".into(),
            builtin: Some("came".into()),
            icon: "bulb".into(),
            about: Some("Came to a Wameedh workshop and checked in.".into()),
            rules: vec![Rule::default()],
            ..Badge::default()
        };
        form.fill(Lang::Fr, Some(&came));
        assert_eq!(form.name.get_untracked(), "Venu à un atelier");
        let same = form.written(Lang::Fr).unwrap();
        assert_eq!(
            (same.name.as_str(), &same.about),
            ("Came to a workshop", &came.about)
        );
        form.name.set("Présent".into());
        assert_eq!(form.written(Lang::Fr).unwrap().name, "Présent");
        form.name.set("  ".into());
        assert!(form.written(Lang::Fr).is_none() && form.no_name.get_untracked());
    }

    #[test]
    fn a_picture_is_asked_for_when_chosen() {
        let owner = Owner::new();
        owner.set();
        let form = BadgeForm::new();
        form.fill(Lang::En, None);
        form.name.set("Finalist".into());
        form.mark.set("image".into());
        assert!(form.written(Lang::En).is_none() && form.no_image.get_untracked());
        form.picture.set(Some("p".into()));
        form.how.set("hand".into());
        let b = form.written(Lang::En).unwrap();
        assert!(b.by_hand && b.rules.is_empty() && b.picture.is_some());
    }
}
