//! A team or a project that borrows (P9.04 New group, 336:33632; P9.07 Edit the group): its
//! name, its lead and its members, each an account or only a name. Only its name is needed.
//! Lend shows it as a step of its own; the borrower's page as a form.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::loans::{Borrower, Found, Member};

use super::logistics_form::tidy;
use super::logistics_inventory::with_n;
use super::logistics_lend::{form_page, with_code, wrong};
use super::logistics_words::{found_line, without_account};
use crate::app::Ui;
use crate::controls::{Button, ButtonKind, IconButton, ListCard, ListRow, RowEnd, TextField};
use crate::i18n::t;
use crate::icons::Icon;

/// Someone of the group, and the line that tells them from another of the same name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mate {
    pub who: Found,
    pub line: String,
}

#[derive(Clone, Copy)]
pub struct GroupForm {
    pub open: RwSignal<bool>,
    pub name: RwSignal<String>,
    /// What is typed under "Lead", and who was picked.
    pub lead_words: RwSignal<String>,
    pub lead: RwSignal<Option<Found>>,
    pub lead_found: RwSignal<Option<Vec<Found>>>,
    /// The number of a lead without an account.
    pub lead_phone: RwSignal<String>,
    pub mates: RwSignal<Vec<Mate>>,
    /// What is typed under "Add a member". Whoever is picked goes to `mates`, so `add` stays None.
    pub add_words: RwSignal<String>,
    pub add: RwSignal<Option<Found>>,
    pub add_found: RwSignal<Option<Vec<Found>>>,
    /// The button was pressed: a missing name says so.
    pub tried: RwSignal<bool>,
    pub busy: RwSignal<bool>,
    pub failed: RwSignal<Option<String>>,
}

impl GroupForm {
    pub fn new() -> Self {
        let text = || RwSignal::new(String::new());
        Self {
            open: RwSignal::new(false),
            name: text(),
            lead_words: text(),
            lead: RwSignal::new(None),
            lead_found: RwSignal::new(None),
            lead_phone: text(),
            mates: RwSignal::new(vec![]),
            add_words: text(),
            add: RwSignal::new(None),
            add_found: RwSignal::new(None),
            tried: RwSignal::new(false),
            busy: RwSignal::new(false),
            failed: RwSignal::new(None),
        }
    }

    pub fn clear(&self) {
        for s in [self.name, self.lead_words, self.lead_phone, self.add_words] {
            s.set(String::new());
        }
        self.lead.set(None);
        self.lead_found.set(None);
        self.mates.set(vec![]);
        self.add_found.set(None);
        self.tried.set(false);
        self.busy.set(false);
        self.failed.set(None);
    }

    /// A new one, called what was typed in Lend.
    pub fn start(&self, name: String) {
        self.clear();
        self.name.set(name);
        self.open.set(true);
    }

    pub fn edit(&self, lang: Lang, b: &Borrower) {
        self.start(b.name.clone());
        let mut mates = vec![];
        for m in &b.members {
            let who = Found {
                person: m.person.clone(),
                name: m.name.clone(),
                phone: m.phone.clone(),
                ..Default::default()
            };
            if m.lead {
                self.lead_phone.set(m.phone.clone().unwrap_or_default());
                self.lead_words.set(m.name.clone());
                self.lead.set(Some(who));
            } else {
                mates.push(mate(lang, who, false));
            }
        }
        self.mates.set(mates);
    }

    /// Who is in it: the lead first, each account once. A name still in a field counts.
    pub fn members(&self) -> Vec<Member> {
        let typed = |words: RwSignal<String>| {
            Some(tidy(&words.get_untracked()))
                .filter(|n| !n.is_empty())
                .map(|name| Found {
                    name,
                    ..Default::default()
                })
        };
        let phone = Some(tidy(&self.lead_phone.get_untracked())).filter(|p| !p.is_empty());
        let lead = self.lead.get_untracked().or_else(|| typed(self.lead_words));
        let lead = lead.map(|f| Found { phone, ..f });
        let mates = self.mates.get_untracked().into_iter().map(|m| m.who);
        gathered(lead, mates.chain(typed(self.add_words)))
    }

    /// Whether what is written can be sent; else it says what is missing.
    pub fn ready(&self) -> bool {
        self.tried.set(true);
        self.name
            .with_untracked(|n| (1..=120).contains(&n.trim().chars().count()))
            && self.members().iter().all(|m| {
                let phone = m.phone.as_deref().unwrap_or_default();
                m.name.chars().count() <= 120 && phone.chars().count() <= 40
            })
    }
}

impl Default for GroupForm {
    fn default() -> Self {
        Self::new()
    }
}

fn gathered(lead: Option<Found>, mates: impl Iterator<Item = Found>) -> Vec<Member> {
    let mut all: Vec<Member> = vec![];
    let is_lead = lead.is_some();
    for (i, f) in lead.into_iter().chain(mates).enumerate() {
        let there = f.person.is_some() && all.iter().any(|m| m.person == f.person);
        if !there {
            all.push(Member {
                phone: f.phone.filter(|_| f.person.is_none()),
                person: f.person,
                name: f.name,
                lead: is_lead && i == 0,
            });
        }
    }
    all
}

fn mate(lang: Lang, who: Found, line: bool) -> Mate {
    let line = match who.person {
        None => without_account(lang, None),
        Some(_) if line => found_line(lang, &who),
        // Read back with the group: only its name came.
        Some(_) => String::new(),
    };
    Mate { who, line }
}

/// The fields; each place that has them gives its own title and buttons.
#[component]
pub fn GroupFields(form: GroupForm) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    // Typing over the lead's name picks nobody again.
    Effect::new(move |_| {
        let words = form.lead_words.get();
        let other = |f: &Option<Found>| f.as_ref().is_some_and(|f| f.name != words);
        if form.lead.with_untracked(other) {
            form.lead.set(None);
        }
    });
    let name_wrong = Signal::derive(move || {
        let lang = ui.lang.get();
        form.name.with(|n| match n.trim().chars().count() {
            0 if form.tried.get() => Some(t(lang, "ln-gr-name-missing", None)),
            0..=120 => None,
            _ => Some(with_n(lang, "itf-too-long", 120)),
        })
    });
    let too_long = move |words: RwSignal<String>| {
        Signal::derive(move || {
            words.with(|w| {
                (w.trim().chars().count() > 120).then(|| with_n(ui.lang.get(), "itf-too-long", 120))
            })
        })
    };
    // Whoever is there already isn't offered again.
    let there = move |f: &Found| {
        f.person.is_some()
            && (form
                .lead
                .with(|l| l.as_ref().is_some_and(|l| l.person == f.person))
                || form
                    .mates
                    .with(|l| l.iter().any(|m| m.who.person == f.person)))
    };
    let results = move |words: RwSignal<String>,
                        found: RwSignal<Option<Vec<Found>>>,
                        pick: Callback<Found>| {
        let lang = ui.lang.get();
        // Here, not in the list below, which would not hear of a change.
        let all: Vec<Found> = found
            .get()?
            .into_iter()
            .filter(|f| f.person.is_some() && !there(f))
            .collect();
        let typed = tidy(&words.get());
        let mut a = FluentArgs::new();
        a.set("name", typed.clone());
        let own = Callback::new(move |_: ()| {
            pick.run(Found {
                name: typed.clone(),
                ..Default::default()
            })
        });
        Some(view! {
            <ListCard>
                {all.into_iter().map(|f| {
                    let (name, line) = (f.name.clone(), found_line(lang, &f));
                    view! {
                        <ListRow title=name caption=Signal::stored(line) end=RowEnd::Chevron
                            on_click=Callback::new(move |_| pick.run(f.clone())) />
                    }
                }).collect_view()}
                <ListRow title=t(lang, "ln-gr-own", Some(&a)) caption=tr("ln-gr-own-line") end=RowEnd::Chevron on_click=own />
            </ListCard>
        })
    };
    let pick_lead = Callback::new(move |f: Found| {
        form.mates
            .update(|l| l.retain(|m| f.person.is_none() || m.who.person != f.person));
        form.lead_words.set(f.name.clone());
        form.lead.set(Some(f));
        form.lead_found.set(None);
    });
    let pick_mate = Callback::new(move |f: Found| {
        let m = mate(ui.lang.get_untracked(), f, true);
        form.mates.update(|l| l.push(m));
        form.add_words.set(String::new());
        form.add_found.set(None);
    });
    let mates = move || {
        let lang = ui.lang.get();
        form.mates
            .get()
            .into_iter()
            .enumerate()
            .map(|(i, m)| {
                let mut a = FluentArgs::new();
                a.set("name", m.who.name.clone());
                let off = t(lang, "ln-take-off", Some(&a));
                view! {
                    <div class="ln-mate">
                        <span class="ln-line-text">
                            <span class="t-body-strong lg-name lg-own">{m.who.name}</span>
                            {(!m.line.is_empty()).then(|| view! { <span class="t-caption lg-copy">{m.line}</span> })}
                        </span>
                        <IconButton icon=Icon::Close label=Signal::stored(off)
                            on_click=Callback::new(move |_| form.mates.update(|l| { l.remove(i); })) />
                    </div>
                }
            })
            .collect_view()
    };
    // Someone without an account has no profile to call them from.
    let alone = Memo::new(move |_| match form.lead.get() {
        Some(f) => f.person.is_none(),
        None => form.lead_words.with(|w| !w.trim().is_empty()),
    });
    let phone_long = Signal::derive(move || {
        let long = form.lead_phone.with(|p| p.trim().chars().count() > 40);
        long.then(|| with_n(ui.lang.get(), "itf-too-long", 40))
    });
    view! {
        <TextField label=tr("ln-gr-name") value=form.name error=name_wrong autocomplete="off" />
        <TextField label=tr("ln-gr-lead") value=form.lead_words error=too_long(form.lead_words) autocomplete="off" />
        {move || form.lead.with(Option::is_none).then(|| results(form.lead_words, form.lead_found, pick_lead))}
        {move || alone.get().then(|| view! {
            <TextField label=tr("ln-gr-phone") value=form.lead_phone error=phone_long kind="tel" inputmode="tel" autocomplete="off" />
        })}
        <p class="t-label lg-copy">{tr("ln-gr-members")}</p>
        {mates}
        <TextField label=tr("ln-gr-add") value=form.add_words error=too_long(form.add_words) autocomplete="off" />
        {move || results(form.add_words, form.add_found, pick_mate)}
    }
}

/// P9.07 Edit the group.
#[component]
pub fn GroupEdit(
    form: GroupForm,
    phone: bool,
    #[prop(into)] offline: Signal<bool>,
    on_save: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let close = Callback::new(move |_: ()| form.open.set(false));
    let save = Callback::new(move |_: ()| {
        if form.ready() {
            on_save.run(());
        }
    });
    let main = move || view! { <Button label=tr("ln-gr-save") busy=form.busy disabled=offline on_click=save /> };
    let body = view! {
        {move || form.failed.get().map(|c| wrong(with_code(ui.lang.get(), "ln-not-saved", &c)))}
        <GroupFields form=form />
    }
    .into_any();
    let actions = ViewFn::from(move || {
        view! {
            <Button label=tr("give-cancel") kind=ButtonKind::Quiet on_click=close />
            {main}
        }
    });
    let foot = ViewFn::from(move || view! { <div class="lg-foot lg-foot-wide">{main}</div> });
    form_page(
        phone,
        form.open,
        tr("ln-gr-edit"),
        close,
        body,
        actions,
        foot,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn who(person: Option<&str>, name: &str) -> Found {
        Found {
            person: person.map(Into::into),
            name: name.into(),
            ..Default::default()
        }
    }

    #[test]
    fn the_lead_comes_first_and_each_account_once() {
        let mates = || {
            [
                who(Some("a"), "Rami"),
                who(None, "Samir"),
                who(None, "Samir"),
            ]
            .into_iter()
        };
        let all = gathered(Some(who(Some("a"), "Rami")), mates());
        let names: Vec<_> = all.iter().map(|m| (m.name.as_str(), m.lead)).collect();
        // Two people without an account may have the same name.
        assert_eq!(names, [("Rami", true), ("Samir", false), ("Samir", false)]);
        assert!(gathered(None, mates()).iter().all(|m| !m.lead));
    }
}
