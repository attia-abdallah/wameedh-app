//! A field somebody adds to one paper, item or contact (Figma "Own field" 1186:1628): its
//! kind is chosen when it is added (1188:1480) and changed by pressing its name. The same
//! tool everywhere; what is added belongs to that one thing only.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::contacts::{Part, PartKind};
use wasm_bindgen::JsCast;

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, ChoiceMenu, IconButton, Select, SelectOption, TextArea, TextField,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::contacts::capital;
use crate::screens::sessions::{DateTimeSheet, PickBox};
use crate::screens::shell::use_pc;

/// The kinds a field can be, in the order they are offered. A file is added on its own.
pub const KINDS: [PartKind; 6] = [
    PartKind::Text,
    PartKind::Number,
    PartKind::Date,
    PartKind::Link,
    PartKind::YesNo,
    PartKind::Choice,
];

pub fn kind_key(kind: PartKind) -> &'static str {
    match kind {
        PartKind::Text => "own-text",
        PartKind::Number => "own-number",
        PartKind::Date => "own-date",
        PartKind::Link => "own-link",
        PartKind::YesNo => "own-yesno",
        PartKind::Choice => "own-choice",
        PartKind::File => "ct-a-file",
    }
}

fn code(kind: PartKind) -> &'static str {
    match kind {
        PartKind::Text => "text",
        PartKind::Number => "number",
        PartKind::Date => "date",
        PartKind::Link => "link",
        PartKind::YesNo => "yesno",
        PartKind::Choice => "choice",
        PartKind::File => "file",
    }
}

fn of_code(c: &str) -> PartKind {
    KINDS
        .into_iter()
        .find(|k| code(*k) == c)
        .unwrap_or_default()
}

/// What a saved field says, in the reader's language.
pub fn said(lang: Lang, kind: PartKind, value: &str) -> String {
    match kind {
        PartKind::Date => {
            Day::parse(value).map_or_else(|| value.to_string(), |d| d.format_with_weekday(lang))
        }
        PartKind::YesNo => {
            let key = if value == "yes" { "aud-yes" } else { "aud-no" };
            t(lang, key, None)
        }
        _ => value.to_string(),
    }
}

/// Only what a number is made of, in Western digits.
fn number(typed: &str) -> String {
    typed
        .chars()
        .filter_map(|c| match c {
            '\u{0660}'..='\u{0669}' => char::from_digit(c as u32 - 0x0660, 10),
            '\u{066B}' => Some(','),
            '0'..='9' | '.' | ',' | '-' | ' ' => Some(c),
            _ => None,
        })
        .collect()
}

/// A field's kind and what it says while a form is open. What was written under each kind
/// stays, so going back to one finds it again.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OwnValue {
    pub kind: RwSignal<PartKind>,
    text: RwSignal<String>,
    number: RwSignal<String>,
    day: RwSignal<String>,
    link: RwSignal<String>,
    yes: RwSignal<String>,
    /// The key of the choice that is the answer.
    picked: RwSignal<String>,
    choices: RwSignal<Vec<(u32, RwSignal<String>)>>,
    /// Where its choices live: the form, not the button that added them.
    owner: StoredValue<Option<Owner>>,
}

impl OwnValue {
    /// Made under the owner that is current: the form's.
    pub fn new(kind: PartKind, value: &str, choices: &[String]) -> Self {
        let with = |k: PartKind| {
            RwSignal::new(if k == kind {
                value.to_string()
            } else {
                String::new()
            })
        };
        let mut all: Vec<_> = choices.to_vec();
        if kind == PartKind::Choice && !value.is_empty() && !all.iter().any(|c| c == value) {
            all.push(value.to_string());
        }
        let picked = all.iter().position(|c| c == value);
        let mut rows: Vec<_> = (1u32..).zip(all.into_iter().map(RwSignal::new)).collect();
        // Something to choose between, to start with.
        while rows.len() < 2 {
            rows.push((rows.len() as u32 + 1, RwSignal::new(String::new())));
        }
        Self {
            kind: RwSignal::new(kind),
            text: with(PartKind::Text),
            number: with(PartKind::Number),
            day: with(PartKind::Date),
            link: with(PartKind::Link),
            yes: with(PartKind::YesNo),
            picked: RwSignal::new(picked.map(|i| (i + 1).to_string()).unwrap_or_default()),
            choices: RwSignal::new(rows),
            owner: StoredValue::new(Owner::current()),
        }
    }

    /// What it says, as it is saved; empty when nothing is.
    pub fn value(&self) -> String {
        let v = match self.kind.get() {
            PartKind::Number => self.number.get(),
            PartKind::Date => self.day.get(),
            PartKind::Link => self.link.get(),
            PartKind::YesNo => self.yes.get(),
            PartKind::Choice => {
                let key = self.picked.get();
                self.choices.with(|l| {
                    l.iter()
                        .find(|c| c.0.to_string() == key)
                        .map(|c| c.1.get())
                        .unwrap_or_default()
                })
            }
            PartKind::Text | PartKind::File => self.text.get(),
        };
        v.trim().to_string()
    }

    /// What can be chosen, each once; nothing for the other kinds.
    pub fn options(&self) -> Vec<String> {
        if self.kind.get() != PartKind::Choice {
            return Vec::new();
        }
        let mut all = Vec::<String>::new();
        for c in self.choices.get() {
            let c = c.1.get().trim().to_string();
            if !c.is_empty() && !all.contains(&c) {
                all.push(c);
            }
        }
        all
    }

    /// Another kind: what was written is taken along when it can be one.
    fn turn(&self, to: PartKind) {
        let (from, was) = untrack(|| (self.kind.get(), self.value()));
        let takes = |s: RwSignal<String>, v: String| {
            if !v.is_empty() && s.with_untracked(String::is_empty) {
                s.set(v);
            }
        };
        match to {
            PartKind::Text if from != PartKind::YesNo => takes(self.text, was),
            PartKind::Number if number(&was) == was => takes(self.number, was),
            PartKind::Date if Day::parse(&was).is_some() => takes(self.day, was),
            PartKind::Link if was.contains('.') && !was.contains(char::is_whitespace) => {
                takes(self.link, was);
            }
            _ => {}
        }
        self.kind.set(to);
    }

    fn add_choice(&self) -> u32 {
        let key = self
            .choices
            .with_untracked(|l| l.iter().map(|c| c.0).max().unwrap_or(0) + 1);
        let new = || RwSignal::new(String::new());
        let row = match self.owner.get_value() {
            Some(o) => o.with(new),
            None => new(),
        };
        self.choices.update(|l| l.push((key, row)));
        key
    }
}

/// A field somebody added, while its form is open.
#[derive(Clone, Copy, PartialEq)]
struct OwnRow {
    key: u32,
    label: RwSignal<String>,
    says: OwnValue,
}

/// The fields somebody added to one thing, in their order.
#[derive(Clone, Copy)]
pub struct OwnFields {
    rows: RwSignal<Vec<OwnRow>>,
    next: StoredValue<u32>,
    owner: StoredValue<Option<Owner>>,
}

impl OwnFields {
    pub fn new() -> Self {
        Self {
            rows: RwSignal::new(Vec::new()),
            next: StoredValue::new(1),
            owner: StoredValue::new(Owner::current()),
        }
    }

    fn add(&self, part: &Part) -> u32 {
        let key = self.next.get_value();
        self.next.set_value(key + 1);
        let make = || OwnRow {
            key,
            label: RwSignal::new(part.label.clone()),
            says: OwnValue::new(part.kind, &part.value, &part.choices),
        };
        let row = match self.owner.get_value() {
            Some(o) => o.with(make),
            None => make(),
        };
        self.rows.update(|r| r.push(row));
        key
    }

    pub fn fill(&self, parts: &[Part]) {
        self.rows.set(Vec::new());
        for p in parts {
            self.add(p);
        }
    }

    /// As they are saved: one that says nothing isn't.
    pub fn parts(&self) -> Vec<Part> {
        self.rows
            .get()
            .into_iter()
            .map(|r| Part {
                kind: r.says.kind.get(),
                label: r.label.get().trim().into(),
                value: r.says.value(),
                choices: r.says.options(),
                ..Part::default()
            })
            .filter(|p| !p.value.is_empty())
            .collect()
    }
}

impl Default for OwnFields {
    fn default() -> Self {
        Self::new()
    }
}

/// The fields added, one under the other, and the button that adds one.
#[component]
pub fn OwnFieldsEditor(of: OwnFields) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |id: &'static str| Signal::derive(move || t(ui.lang.get(), id, None));
    let row = move |r: OwnRow| {
        let remove = Callback::new(move |_| of.rows.update(|all| all.retain(|x| x.key != r.key)));
        view! {
            <div class="ct-part" data-row=r.key>
                <div class="ct-part-head">
                    <OwnKind of=r.says />
                    <Button label=tr("up-remove") kind=ButtonKind::Quiet on_click=remove />
                </div>
                <TextField label=tr("ct-what-it-is") value=r.label autocomplete="off" />
                <OwnAnswer of=r.says />
            </div>
        }
    };
    let add = Callback::new(move |kind: PartKind| {
        let key = of.add(&Part {
            kind,
            ..Part::default()
        });
        // Once the list of kinds is gone.
        set_timeout(
            move || {
                let at = format!("[data-row=\"{key}\"] input");
                if let Some(el) = document()
                    .query_selector(&at)
                    .ok()
                    .flatten()
                    .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
                {
                    let _ = el.focus();
                }
            },
            std::time::Duration::from_millis(200),
        );
    });
    view! {
        <For each=move || of.rows.get() key=|r| r.key let:r>{row(r)}</For>
        <AddField kind=ButtonKind::Secondary on_pick=add />
    }
}

/// Debug addresses: one of each kind, as Figma has them: name, kind, value, choices.
pub fn sample(lang: Lang) -> Vec<(String, PartKind, String, Vec<String>)> {
    let say = |en: &str, fr: &str, ar: &str| {
        match lang {
            Lang::En => en,
            Lang::Fr => fr,
            Lang::Ar => ar,
        }
        .to_string()
    };
    let good = say("Good", "Bon", "جيدة");
    vec![
        (
            say("What they said", "Ce qu’ils ont dit", "ماذا قالوا"),
            PartKind::Text,
            say(
                "They accept the hall from 14:00 to 18:00, with the sound system. We bring our own extension cords, and someone from the club stays until the doors are closed.",
                "Ils acceptent la salle de 14:00 à 18:00, avec la sono. On apporte nos rallonges, et quelqu’un du club reste jusqu’à la fermeture des portes.",
                "يوافقون على القاعة من 14:00 إلى 18:00 مع نظام الصوت. نحضر أسلاك التمديد الخاصة بنا، ويبقى أحد من النادي حتى تُغلق الأبواب.",
            ),
            vec![],
        ),
        (
            say("Voltage (V)", "Tension (V)", "التوتر (V)"),
            PartKind::Number,
            "5".into(),
            vec![],
        ),
        (
            say("Next visit", "Prochaine visite", "الزيارة القادمة"),
            PartKind::Date,
            "2027-01-12".into(),
            vec![],
        ),
        (
            say("Their catalogue", "Leur catalogue", "دليل منتجاتهم"),
            PartKind::Link,
            "brandt.dz/catalogue".into(),
            vec![],
        ),
        (
            say("Signed by the dean", "Signé par le doyen", "وقّعه العميد"),
            PartKind::YesNo,
            "yes".into(),
            vec![],
        ),
        (
            say("Condition", "État", "الحالة"),
            PartKind::Choice,
            good.clone(),
            vec![
                say("New", "Neuf", "جديدة"),
                good,
                say("To repair", "À réparer", "للإصلاح"),
            ],
        ),
    ]
}

/// The field's kind as a quiet word; pressing it offers the others.
#[component]
pub fn OwnKind(of: OwnValue) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let open = RwSignal::new(false);
    let pc = use_pc();
    let phone = Signal::derive(move || !pc.get());
    let word = move || t(ui.lang.get(), kind_key(of.kind.get()), None);
    let chosen = RwSignal::new(String::new());
    Effect::new(move |_| chosen.set(code(of.kind.get()).into()));
    view! {
        <span class="menu-anchor own-kind" on:keydown=move |ev| if ev.key() == "Escape" && open.get_untracked() {
            ev.stop_propagation();
            ev.prevent_default();
            open.set(false);
        }>
            <button type="button" class="own-kind-button t-label" aria-haspopup="listbox"
                aria-expanded=move || open.get().to_string()
                aria-label=move || {
                    let mut a = FluentArgs::new();
                    a.set("kind", word());
                    t(ui.lang.get(), "own-change", Some(&a))
                }
                on:click=move |_| open.update(|o| *o = !*o)>
                {word}
                <IconView icon=Icon::ChevronDown size=20 />
            </button>
            <ChoiceMenu title=Signal::derive(move || t(ui.lang.get(), "own-kinds", None)) options=kinds(ui)
                value=chosen open=open phone=phone
                on_pick=Callback::new(move |c: String| of.turn(of_code(&c))) />
        </span>
    }
}

fn kinds(ui: Ui) -> Signal<Vec<(String, String)>> {
    Signal::derive(move || {
        let lang = ui.lang.get();
        KINDS
            .map(|k| (code(k).to_string(), t(lang, kind_key(k), None)))
            .to_vec()
    })
}

/// "Add a field": a button that offers the kinds.
#[component]
pub fn AddField(kind: ButtonKind, on_pick: Callback<PartKind>) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let open = RwSignal::new(false);
    let pc = use_pc();
    let phone = Signal::derive(move || !pc.get());
    let label = Signal::derive(move || t(ui.lang.get(), "own-add", None));
    view! {
        <div class="menu-anchor menu-anchor-wide own-add" on:keydown=move |ev| if ev.key() == "Escape" && open.get_untracked() {
            ev.stop_propagation();
            ev.prevent_default();
            open.set(false);
        }>
            <Button label=label kind=kind on_click=Callback::new(move |_| open.update(|o| *o = !*o)) />
            <ChoiceMenu title=label options=kinds(ui) value=RwSignal::new(String::new()) open=open phone=phone
                on_pick=Callback::new(move |c: String| on_pick.run(of_code(&c))) />
        </div>
    }
}

/// What the field says, asked the way its kind is. `label` names it when the field's own
/// name isn't written above.
#[component]
pub fn OwnAnswer(
    of: OwnValue,
    #[prop(optional, into)] label: Option<Signal<String>>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |id: &'static str| Signal::derive(move || t(ui.lang.get(), id, None));
    let called = move |id: &'static str| label.unwrap_or_else(|| tr(id));
    move || {
        match of.kind.get() {
        PartKind::Text | PartKind::File => view! {
            <div class="own-long"><TextArea label=called("ct-own-value") value=of.text /></div>
        }
        .into_any(),
        PartKind::Number => {
            Effect::new(move |_| {
                let clean = of.number.with(|v| number(v));
                if of.number.with_untracked(|v| *v != clean) {
                    of.number.set(clean);
                }
            });
            view! { <TextField label=called("own-number") value=of.number inputmode="decimal" autocomplete="off" /> }
                .into_any()
        }
        PartKind::Link => view! {
            <TextField label=called("ct-link") value=of.link kind="url" inputmode="url" autocomplete="off" />
        }
        .into_any(),
        PartKind::Date => {
            let open = RwSignal::new(false);
            let shown = Signal::derive(move || {
                Day::parse(&of.day.get())
                    .map(|d| capital(&d.format_with_weekday(ui.lang.get())))
                    .unwrap_or_default()
            });
            view! {
                <PickBox label=called("own-day") shown=shown on_click=Callback::new(move |_| open.set(true)) />
                <DateTimeSheet open=open day=of.day starts=RwSignal::new(String::new()) ends=RwSignal::new(String::new())
                    marked=Signal::stored(Vec::new()) focus=RwSignal::new("date") day_only=true />
            }
            .into_any()
        }
        PartKind::YesNo => {
            let one = move |v: &'static str, word: &'static str| {
                let on = move || of.yes.with(|y| y == v);
                view! {
                    <button type="button" role="radio" class="choice-option t-label" class:choice-chosen=on
                        aria-checked=move || on().to_string() on:click=move |_| of.yes.set(v.into())>{tr(word)}</button>
                }
            };
            view! {
                <div class="field">
                    {label.map(|l| view! { <span class="field-label t-label">{l}</span> })}
                    <div class="choice own-yes" role="radiogroup" aria-label=called("own-yesno")>
                        {one("yes", "aud-yes")}
                        {one("no", "aud-no")}
                    </div>
                </div>
            }
            .into_any()
        }
        PartKind::Choice => view! { <Choices of=of answer=called("own-answer") /> }.into_any(),
    }
    }
}

/// The answer, and under it what can be chosen.
#[component]
fn Choices(of: OwnValue, answer: Signal<String>) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |id: &'static str| Signal::derive(move || t(ui.lang.get(), id, None));
    let options = Signal::derive(move || {
        of.choices.with(|l| {
            l.iter()
                .map(|(k, c)| SelectOption {
                    value: k.to_string(),
                    label: c.get().trim().to_string(),
                })
                .filter(|o| !o.label.is_empty())
                .collect::<Vec<_>>()
        })
    });
    let list = NodeRef::<leptos::html::Div>::new();
    let row = move |(key, value): (u32, RwSignal<String>)| {
        let at = move || {
            of.choices
                .with(|l| l.iter().position(|c| c.0 == key).unwrap_or(0) + 1)
        };
        let name = Signal::derive(move || {
            let mut a = FluentArgs::new();
            a.set("n", at() as u32);
            t(ui.lang.get(), "own-choice-n", Some(&a))
        });
        let remove = Signal::derive(move || {
            let mut a = FluentArgs::new();
            let said = value.with(|v| v.trim().to_string());
            a.set("name", if said.is_empty() { name.get() } else { said });
            t(ui.lang.get(), "ct-remove", Some(&a))
        });
        view! {
            <div class="own-choice">
                <TextField label=name value=value autocomplete="off" />
                <IconButton icon=Icon::Close label=remove on_click=Callback::new(move |_| {
                    if of.picked.with_untracked(|p| *p == key.to_string()) {
                        of.picked.set(String::new());
                    }
                    of.choices.update(|l| l.retain(|c| c.0 != key));
                }) />
            </div>
        }
    };
    view! {
        <Select label=answer options=options value=of.picked />
        <div class="own-choices" role="group" aria-label=tr("own-choices") node_ref=list>
            <span class="field-label t-label">{tr("own-choices")}</span>
            <For each=move || of.choices.get() key=|c| c.0 let:c>{row(c)}</For>
            <Button label=tr("own-choice-add") kind=ButtonKind::Quiet on_click=Callback::new(move |_| {
                of.add_choice();
                request_animation_frame(move || {
                    use leptos::wasm_bindgen::JsCast;
                    if let Some(all) = list
                        .try_get_untracked()
                        .flatten()
                        .and_then(|l| l.query_selector_all(".own-choice input").ok())
                        && let Some(e) = all.item(all.length().saturating_sub(1))
                        && let Ok(e) = e.dyn_into::<web_sys::HtmlElement>()
                    {
                        let _ = e.focus();
                    }
                });
            }) />
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kind_changed_and_changed_back_loses_nothing() {
        Owner::new().with(|| {
            let v = OwnValue::new(PartKind::Text, "brandt.dz", &[]);
            v.turn(PartKind::YesNo);
            assert_eq!(v.value(), "");
            v.turn(PartKind::Text);
            assert_eq!(v.value(), "brandt.dz");
            v.turn(PartKind::Link);
            assert_eq!(v.value(), "brandt.dz");
            v.turn(PartKind::Number);
            assert_eq!(v.value(), "");
        });
    }

    #[test]
    fn the_answer_follows_its_choice() {
        Owner::new().with(|| {
            let v = OwnValue::new(PartKind::Choice, "Good", &["New".into(), "Good".into()]);
            v.choices.get()[1].1.set("Very good".into());
            assert_eq!(v.value(), "Very good");
            let key = v.add_choice();
            assert_eq!(key, 3);
            assert_eq!(v.options(), ["New", "Very good"]);
            v.turn(PartKind::Text);
            assert!(v.options().is_empty());
            // An answer that was never among them is one.
            let v = OwnValue::new(PartKind::Choice, "Old", &["New".into()]);
            assert_eq!((v.value(), v.options().len()), ("Old".into(), 2));
        });
    }

    #[test]
    fn a_number_is_in_western_digits() {
        assert_eq!(number("٣٫٥ V"), "3,5 ");
        assert_eq!(number("-12.5"), "-12.5");
    }
}
