//! P4.11 Feedback before the certificate (640:99074, 640:99302, 640:99582, phone 654:4048):
//! off, or on with who is asked and the questions, which open in the form builder
//! (642:983). On PC each change is saved as it is made; a phone has Save.

use std::collections::BTreeSet;

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::{ErrorCode, Lang};
use wameedh_supa::feedback::{Candidate, Candidates, Setup};

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, Checkbox, IconButton, SearchField, Select, SelectOption, SkeletonRow,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::certificate_forms::role_name;
use crate::screens::certificates_confirm::{with, with_n};
use crate::screens::contacts::{joined, offline_line};
use crate::screens::form_builder::{FormBuilder, feedback_caption, label};
use crate::screens::question_editor::rule;
use crate::screens::reorder::{ReorderList, ReorderRow, moved};
use crate::screens::search::plain;
use crate::shared::load::{Load, load_error};

/// On, and the chosen people; None for everyone.
type Kept = (bool, Option<BTreeSet<String>>);

#[derive(Clone, Copy)]
pub struct SetupForm {
    pub on: RwSignal<bool>,
    /// "everyone" or "chosen".
    pub who: RwSignal<String>,
    pub chosen: RwSignal<BTreeSet<String>>,
    pub people: RwSignal<Load<Candidates>>,
    pub search: RwSignal<String>,
    pub saving: RwSignal<bool>,
    pub again: RwSignal<bool>,
    pub failed: RwSignal<Option<ErrorCode>>,
    /// What the server has.
    pub kept: RwSignal<Kept>,
    /// Chosen people starts with everyone, once their list is read.
    pub all_first: RwSignal<bool>,
    /// Its questions are open in the form builder.
    pub building: RwSignal<bool>,
}

impl SetupForm {
    pub fn new() -> Self {
        Self {
            on: RwSignal::new(false),
            who: RwSignal::new("everyone".into()),
            chosen: RwSignal::new(BTreeSet::new()),
            people: RwSignal::new(Load::Loading),
            search: RwSignal::new(String::new()),
            saving: RwSignal::new(false),
            again: RwSignal::new(false),
            failed: RwSignal::new(None),
            kept: RwSignal::new((false, None)),
            all_first: RwSignal::new(false),
            building: RwSignal::new(false),
        }
    }

    pub fn fill(&self, s: &Setup) {
        let chosen: BTreeSet<String> = s.people.iter().cloned().collect();
        self.kept.set((s.on, (!s.everyone).then(|| chosen.clone())));
        self.on.set(s.on);
        self.who
            .set(if s.everyone { "everyone" } else { "chosen" }.into());
        self.chosen.set(chosen);
        self.search.set(String::new());
        self.failed.set(None);
        self.all_first.set(false);
        self.building.set(false);
    }

    pub fn now(&self) -> Kept {
        let everyone = self.who.with(|w| w != "chosen");
        (self.on.get(), (!everyone).then(|| self.chosen.get()))
    }

    /// Something to save, with the list it starts from there.
    fn changed(&self) -> bool {
        !self.all_first.get() && self.now() != self.kept.get()
    }
}

impl Default for SetupForm {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Copy)]
pub struct SetupActs {
    pub on_save: Callback<()>,
    pub on_save_questions: Callback<()>,
    /// Reads the people there are to choose from again.
    pub on_people: Callback<()>,
}

/// "On. 3 questions, 12 people", under the part's name.
pub fn line(lang: Lang, s: &Setup) -> String {
    if !s.on {
        return t(lang, "fd-off", None);
    }
    if s.asked() == 0 {
        return t(lang, "fd-on-none", None);
    }
    let who = if s.everyone {
        t(lang, "fd-everyone-line", None)
    } else {
        with_n(lang, "fd-people-n", s.people.len())
    };
    with(
        lang,
        "fd-on",
        &[
            ("questions", with_n(lang, "we-questions", s.questions.len())),
            ("who", who),
        ],
    )
}

/// "3 of 3 sessions", "1 of 3, 2 absent"; what someone of the team did.
fn person_line(lang: Lang, sessions: u32, c: &Candidate) -> String {
    if let Some(r) = &c.role {
        return role_name(lang, r);
    }
    if c.came + c.justified + c.absent == 0 {
        return String::new();
    }
    let parts = [("n", c.came.to_string()), ("all", sessions.to_string())];
    let justified = (c.justified > 0).then(|| with_n(lang, "cc-n-justified", c.justified as usize));
    let absent = (c.absent > 0).then(|| with_n(lang, "cc-n-absent", c.absent as usize));
    if justified.is_none() && absent.is_none() {
        let mut a = FluentArgs::new();
        a.set("n", c.came);
        a.set("all", sessions);
        return t(lang, "fd-came-all", Some(&a));
    }
    let came = with(lang, "cc-came", &parts);
    joined(
        lang,
        &[Some(&came), justified.as_deref(), absent.as_deref()],
    )
}

#[component]
pub fn FeedbackSetup(
    form: SetupForm,
    questions: FormBuilder,
    acts: SetupActs,
    phone: bool,
    can_edit: bool,
    offline: Signal<bool>,
    on_back: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let disabled = Signal::derive(move || !can_edit || offline.get());
    // Going to Chosen people for the first time ticks everyone.
    Effect::new(move |was: Option<String>| {
        let who = form.who.get();
        if was.is_some_and(|w| w != who) {
            let none = form.chosen.with_untracked(BTreeSet::is_empty);
            form.all_first.set(who == "chosen" && none);
        }
        who
    });
    Effect::new(move |_| {
        if !form.all_first.get() {
            return;
        }
        if let Load::Ready(c) = form.people.get() {
            form.chosen
                .set(c.people.into_iter().map(|p| p.id).collect());
            form.all_first.set(false);
        }
    });
    if !phone {
        Effect::new(move |_| {
            if can_edit && !offline.get() && form.changed() {
                acts.on_save.run(());
            }
        });
    }
    let banner = move || {
        form.failed.get().or_else(|| questions.failed.get()).map(|code| {
            view! {
                <p class="form-message form-message-error t-label-regular" role="alert">
                    <IconView icon=Icon::Alert size=18 />
                    <span>{with(ui.lang.get(), "wb-failed", &[("code", code.as_str().to_string())])}</span>
                </p>
            }
        })
    };
    let whom = Signal::derive(move || {
        [("everyone", "fd-everyone"), ("chosen", "fd-chosen")]
            .map(|(v, k)| SelectOption {
                value: v.into(),
                label: t(ui.lang.get(), k, None),
            })
            .to_vec()
    });
    let count = move || {
        form.people.with(|p| match p {
            Load::Ready(c) => {
                let n = form
                    .chosen
                    .with(|s| c.people.iter().filter(|p| s.contains(&p.id)).count());
                with(
                    ui.lang.get(),
                    "cc-came",
                    &[("n", n.to_string()), ("all", c.people.len().to_string())],
                )
            }
            _ => String::new(),
        })
    };
    let row = move |lang: Lang, sessions: u32, c: Candidate| {
        let id = StoredValue::new(c.id.clone());
        let is_on = move || form.chosen.with(|s| id.with_value(|id| s.contains(id)));
        let ticked = RwSignal::new(untrack(is_on));
        // The set is what counts; the box follows it and writes to it.
        Effect::new(move |_| {
            let on = is_on();
            if ticked.get_untracked() != on {
                ticked.set(on);
            }
        });
        Effect::new(move |was: Option<bool>| {
            let on = ticked.get();
            if was.is_some_and(|w| w != on) && untrack(is_on) != on {
                form.chosen.update(|s| {
                    let id = id.get_value();
                    if on {
                        s.insert(id);
                    } else {
                        s.remove(&id);
                    }
                });
            }
            on
        });
        let caption = person_line(lang, sessions, &c);
        view! {
            <div class="fbk-person">
                <Checkbox checked=ticked label=c.name.clone() disabled=disabled />
                <span class="row-text">
                    <span class="t-body fbk-name" dir="auto">{c.name}</span>
                    {(!caption.is_empty()).then(|| view! { <span class="t-label-regular fbk-line">{caption}</span> })}
                </span>
            </div>
        }
    };
    let found = Memo::new(move |_| {
        let words = form.search.with(|s| plain(s));
        form.people.with(|p| match p {
            Load::Ready(c) => Some((
                c.sessions,
                c.people
                    .iter()
                    .filter(|p| {
                        let name = plain(&p.name);
                        words.split_whitespace().all(|w| name.contains(w))
                    })
                    .cloned()
                    .collect::<Vec<_>>(),
            )),
            _ => None,
        })
    });
    let people = move || {
        if form.who.with(|w| w != "chosen") {
            return None;
        }
        let lang = ui.lang.get();
        if let Load::Error(code) = form.people.get() {
            return Some(load_error(lang, "fd-people-error", code, acts.on_people));
        }
        let rows = move || match found.get() {
            None => (0..4)
                .map(|_| view! { <SkeletonRow /> })
                .collect_view()
                .into_any(),
            Some((_, l)) if l.is_empty() => {
                let key = if form.search.with(|s| s.trim().is_empty()) {
                    "fd-nobody"
                } else {
                    "fd-no-match"
                };
                view! { <p class="t-label-regular fbk-nobody">{t(lang, key, None)}</p> }.into_any()
            }
            Some((sessions, l)) => l
                .into_iter()
                .map(|c| row(lang, sessions, c))
                .collect_view()
                .into_any(),
        };
        Some(
            view! {
                <div class="list-card fbk-people">
                    <div class="fbk-search">
                        <SearchField hint=tr("fd-search") value=form.search clear_label=tr("search-clear") />
                        <span class="t-label" role="status">{count}</span>
                    </div>
                    {rows}
                </div>
            }
            .into_any(),
        )
    };
    let asked = move || {
        let lang = ui.lang.get();
        let rows: Vec<_> = questions.questions.with(|l| {
            l.iter()
                .enumerate()
                .map(|(i, q)| ReorderRow {
                    key: i.to_string(),
                    label: label(lang, q),
                    caption: feedback_caption(lang, q),
                    lock: false,
                })
                .collect()
        });
        let names: Vec<String> = rows.iter().map(|r| r.label.clone()).collect();
        // A question and its menu open in the builder.
        let more = Callback::new(move |i: usize| {
            let name = names.get(i).cloned().unwrap_or_default();
            can_edit
                .then(|| {
                    view! {
                        <IconButton icon=Icon::More label=with(lang, "fb-more", &[("name", name)]) on_click=Callback::new(move |_| {
                            questions.chosen.set(Some(i));
                            questions.menu_open.set(phone);
                            form.building.set(true);
                        }) />
                    }
                })
                .into_any()
        });
        let open = Callback::new(move |k: String| {
            if can_edit && !offline.get_untracked() {
                questions.chosen.set(None);
                questions.editing.set(Some(k.parse().ok()));
                form.building.set(true);
            }
        });
        let on_move = Callback::new(move |(from, to): (usize, usize)| {
            if disabled.get_untracked() {
                return;
            }
            if let Some(l) = moved(questions.questions.get_untracked(), from, to) {
                questions.questions.set(l);
                acts.on_save_questions.run(());
            }
        });
        view! {
            <h3 class="t-label fbk-head">{tr("fd-questions")}</h3>
            {(!rows.is_empty()).then(|| view! { <ReorderList rows=rows on_move=on_move on_open=open more=more /> })}
            {can_edit.then(|| view! {
                <div class="fbk-edit">
                    <Button label=tr("fd-edit-questions") kind=ButtonKind::Secondary disabled=offline
                        on_click=Callback::new(move |()| form.building.set(true)) />
                </div>
            })}
        }
    };
    let save = Callback::new(move |()| {
        if form.changed() {
            acts.on_save.run(());
        }
    });
    let shown = Memo::new(move |_| form.on.get());
    view! {
        <div class="wb fd" class:wb-phone=phone>
            {phone.then(|| view! {
                <nav class="auth-nav give-nav">
                    <IconButton icon=Icon::Back label=tr("go-back") on_click=on_back />
                </nav>
            })}
            <h2 class=if phone { "t-large-title wb-title" } else { "t-title wb-title" }>{tr("we-part-feedback")}</h2>
            {move || offline.get().then(|| offline_line(ui.lang.get(), None))}
            {banner}
            {rule(tr("fd-ask"), None, form.on, disabled)}
            {move || shown.get().then(|| view! {
                <Select label=tr("fd-who") options=whom value=form.who disabled=disabled />
                {people}
                {asked}
            })}
            {(phone && can_edit).then(|| view! {
                <div class="wb-bar"><Button label=tr("wb-save") busy=form.saving disabled=offline on_click=save /></div>
            })}
        </div>
    }
}

/// `#wfd-*`: Figma's Embedded Systems; its questions go in `questions`.
#[cfg(debug_assertions)]
pub fn sample(form: &SetupForm, questions: &FormBuilder, state: &str) -> Setup {
    use serde_json::json;
    let words = |en: &str, fr: &str, ar: &str| json!({ "en": en, "fr": fr, "ar": ar });
    let everyone = !matches!(
        state,
        "chosen" | "nomatch" | "loading" | "error" | "notsaved"
    );
    let setup: Setup = serde_json::from_value(json!({
        "on": state != "off", "everyone": everyone, "may_edit": state != "readonly",
        "people": (0..24).filter(|i| i % 2 == 0 && *i != 4).map(|i| format!("p{i}")).chain(["p3".to_string()]).collect::<Vec<_>>(),
        "questions": if state == "none" { json!([]) } else { json!([
            { "id": "a", "kind": "scale", "required": true, "answered": 18, "settings": { "from": 1, "to": 5 },
              "label": words("How was it?", "C’était comment ?", "كيف كانت؟") },
            { "id": "b", "kind": "picture", "settings": { "picture": "boards", "caption": words("The lab boards", "Les cartes du labo", "لوحات المختبر") } },
            { "id": "c", "kind": "paragraph", "answered": 12, "label": words("What should we change?", "Que faut-il changer ?", "ماذا نغيّر؟") }
        ]) }
    }))
    .unwrap();
    form.fill(&setup);
    let names = [
        ("Amina Belkacem", 3, 0, 0),
        ("Karim Ait Ali", 1, 0, 2),
        ("Sara Meziane", 2, 1, 0),
        ("Imane Cherif", 3, 0, 0),
        ("Yacine Haddad", 3, 0, 0),
    ];
    form.people.set(match state {
        "loading" => Load::Loading,
        "error" => Load::Error("D-500".into()),
        _ => Load::Ready(Candidates {
            sessions: 3,
            people: (0..24)
                .map(|i| {
                    let (name, came, justified, absent) = names[i % 5];
                    Candidate {
                        id: format!("p{i}"),
                        name: name.into(),
                        came,
                        justified,
                        absent,
                        role: (i == 23).then(|| "mentor".into()),
                    }
                })
                .collect(),
        }),
    });
    if state == "nomatch" {
        form.search.set("Zohra".into());
    }
    if state == "notsaved" {
        form.failed.set(Some(ErrorCode::D500));
    }
    questions.questions.set(setup.questions.clone());
    form.building
        .set(matches!(state, "questions" | "preview" | "menu"));
    questions.previewing.set(state == "preview");
    if matches!(state, "questions" | "menu") {
        questions.chosen.set(Some(2));
        questions.menu_open.set(state == "menu");
    }
    setup
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_part_says_whom_it_asks() {
        let q = |kind: &str| wameedh_supa::workshops::FormQuestion {
            kind: kind.into(),
            ..Default::default()
        };
        let plain = |s: &Setup| line(Lang::En, s).replace(['\u{2068}', '\u{2069}'], "");
        let mut s = Setup::default();
        assert_eq!(plain(&s), "Off");
        s.on = true;
        s.questions = vec![q("picture")];
        assert_eq!(plain(&s), "On. No questions yet");
        s.questions = vec![q("scale"), q("picture"), q("paragraph")];
        assert_eq!(
            plain(&s),
            "On. 3 questions, everyone who gets a certificate"
        );
        s.everyone = false;
        s.people = vec!["a".into(), "b".into()];
        assert_eq!(plain(&s), "On. 3 questions, 2 people");
    }

    #[test]
    fn who_came_reads_as_a_line() {
        let c = |came, justified, absent| Candidate {
            came,
            justified,
            absent,
            ..Default::default()
        };
        let say = |c| person_line(Lang::En, 3, &c).replace(['\u{2068}', '\u{2069}'], "");
        assert_eq!(say(c(3, 0, 0)), "3 of 3 sessions");
        assert_eq!(say(c(1, 0, 2)), "1 of 3, 2 absent");
        assert_eq!(say(c(0, 0, 0)), "");
    }
}
