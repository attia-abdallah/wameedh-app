//! P4.02's two sheets: Add someone (114, with or without an account), and Withdraw, which is
//! the app admin's alone.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::given::{Certificates, MadeByHand, NewCertificate, NewMember, Standing};
use wameedh_supa::people::FoundPerson;

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, ChoiceGroup, ChoiceOption, Select, SelectOption, Sheet, Switch, TextArea,
    TextField,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::applications::message;
use crate::screens::no_posts::Finder;
use crate::screens::tagging::PersonSearch;

/// What someone did, as the app names it; anything else is their own words.
const ROLES: [&str; 7] = [
    "attendee",
    "instructor",
    "teacher",
    "mentor",
    "organiser",
    "volunteer",
    "speaker",
];

/// "Instructor", or the words somebody wrote.
pub fn role_name(lang: Lang, role: &str) -> String {
    if ROLES.contains(&role) {
        t(lang, &format!("cc-role-{role}"), None)
    } else {
        role.to_string()
    }
}

#[derive(Clone, Copy)]
pub struct AddForm {
    pub open: RwSignal<bool>,
    /// "yes" or "no".
    pub account: RwSignal<String>,
    pub finder: Finder,
    pub person: RwSignal<Option<FoundPerson>>,
    pub name: RwSignal<String>,
    pub student_id: RwSignal<String>,
    pub email: RwSignal<String>,
    pub role: RwSignal<String>,
    pub own_role: RwSignal<String>,
    pub reason: RwSignal<String>,
    pub line: RwSignal<String>,
    /// The text was changed by hand: it no longer follows the reason.
    apart: RwSignal<bool>,
    /// Add was pressed: what is missing says so.
    pub pressed: RwSignal<bool>,
    pub busy: RwSignal<bool>,
    pub failed: RwSignal<Option<String>>,
}

impl AddForm {
    pub fn new() -> Self {
        let text = || RwSignal::new(String::new());
        Self {
            open: RwSignal::new(false),
            account: RwSignal::new("yes".into()),
            finder: Finder::new(),
            person: RwSignal::new(None),
            name: text(),
            student_id: text(),
            email: text(),
            role: text(),
            own_role: text(),
            reason: text(),
            line: text(),
            apart: RwSignal::new(false),
            pressed: RwSignal::new(false),
            busy: RwSignal::new(false),
            failed: RwSignal::new(None),
        }
    }

    pub fn clear(&self) {
        self.open.set(false);
        self.account.set("yes".into());
        self.other_person();
        for text in [
            self.name,
            self.student_id,
            self.email,
            self.role,
            self.own_role,
            self.reason,
            self.line,
        ] {
            text.set(String::new());
        }
        self.apart.set(false);
        self.pressed.set(false);
        self.busy.set(false);
        self.failed.set(None);
    }

    fn other_person(&self) {
        self.finder.words.set(String::new());
        self.finder.found.set(Vec::new());
        self.finder.none.set(false);
        self.person.set(None);
    }

    pub fn show(&self) {
        self.clear();
        self.open.set(true);
    }

    pub fn with_account(&self) -> bool {
        self.account.with(|a| a == "yes")
    }

    /// Whose it is, by name.
    pub fn whose(&self) -> String {
        if self.with_account() {
            self.person
                .with(|p| p.as_ref().map(|p| p.name.clone()).unwrap_or_default())
        } else {
            self.name.with(|n| n.trim().to_string())
        }
    }

    fn role(&self) -> String {
        match self.role.get().as_str() {
            "other" => self.own_role.with(|r| r.trim().to_string()),
            r => r.to_string(),
        }
    }

    /// Twelve digits, spaces aside; empty is fine.
    fn number(&self) -> Option<String> {
        let n: String = self
            .student_id
            .with(|n| n.chars().filter(|c| !c.is_whitespace()).collect());
        (n.is_empty() || n.len() == 12 && n.bytes().all(|b| b.is_ascii_digit())).then_some(n)
    }

    fn mail(&self) -> Option<String> {
        let m = self.email.with(|m| m.trim().to_string());
        let ok = m
            .split_once('@')
            .is_some_and(|(a, b)| !a.is_empty() && b.contains('.') && !b.ends_with('.'))
            && !m.contains(char::is_whitespace);
        (m.is_empty() || ok).then_some(m)
    }

    /// The text starts as the reason, and follows it until it is changed itself.
    pub fn follow(self) {
        let form = self;
        Effect::new(move |_| {
            let reason = form.reason.get();
            if !form.apart.get_untracked() && form.line.with_untracked(|l| *l != reason) {
                form.line.set(reason);
            }
        });
        Effect::new(move |_| {
            let line = form.line.get();
            if form.open.get_untracked() && form.reason.with_untracked(|r| *r != line) {
                form.apart.set(true);
            }
        });
    }

    /// One made by hand (P4.10), for this workshop or for no event; none while something is
    /// missing.
    pub fn by_hand(&self, workshop: Option<String>, design: Option<String>) -> Option<MadeByHand> {
        let whose = self.whose();
        let reason = self.reason.with(|r| r.trim().to_string());
        let line = self.line.with(|l| l.trim().to_string());
        if whose.is_empty() || reason.is_empty() || line.is_empty() {
            return None;
        }
        let account = self.with_account();
        let (number, mail) = if account {
            Default::default()
        } else {
            (self.number()?, self.mail()?)
        };
        Some(MadeByHand {
            workshop,
            design,
            person: self
                .person
                .with(|p| p.as_ref().map(|p| p.id.clone()))
                .filter(|_| account),
            name: if account { String::new() } else { whose },
            student_id: number,
            email: mail,
            line,
            reason,
            layout: None,
            ..MadeByHand::default()
        })
    }

    /// Someone for a team; none while something is missing.
    pub fn member(&self) -> Option<NewMember> {
        let name = Some(self.whose()).filter(|n| !n.is_empty())?;
        let person = self
            .person
            .with(|p| p.as_ref().map(|p| p.id.clone()))
            .filter(|_| self.with_account());
        let number = if person.is_some() {
            String::new()
        } else {
            self.number()?
        };
        Some(NewMember {
            person,
            name,
            student_id: Some(number).filter(|n| !n.is_empty()),
        })
    }

    /// What is sent; none while something is missing.
    fn filled(&self) -> Option<NewCertificate> {
        let (whose, role) = (self.whose(), self.role());
        let reason = self.reason.with(|r| r.trim().to_string());
        if whose.is_empty() || role.is_empty() || reason.is_empty() {
            return None;
        }
        let account = self.with_account();
        let (number, mail) = if account {
            Default::default()
        } else {
            (self.number()?, self.mail()?)
        };
        Some(NewCertificate {
            person: self
                .person
                .with(|p| p.as_ref().map(|p| p.id.clone()))
                .filter(|_| account),
            name: if account { String::new() } else { whose },
            student_id: number,
            email: mail,
            role,
            line: self.line.with(|l| l.trim().to_string()),
            reason,
        })
    }
}

/// With an account or without one, and who.
#[component]
pub fn WhoseFields(
    form: AddForm,
    /// For a team: no email is asked, nothing is sent to it.
    #[prop(optional)]
    member: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |key: &'static str| Signal::derive(move || t(ui.lang.get(), key, None));
    let accounts = Signal::derive(move || {
        [("yes", "cc-has-account"), ("no", "cc-without-account")]
            .map(|(v, k)| ChoiceOption {
                value: v.into(),
                label: t(ui.lang.get(), k, None),
            })
            .to_vec()
    });
    let wrong = move |bad: Signal<bool>, key: &'static str| {
        Signal::derive(move || {
            (form.pressed.get() && bad.get()).then(|| t(ui.lang.get(), key, None))
        })
    };
    let no_name = Signal::derive(move || form.whose().is_empty());
    let bad_number = Signal::derive(move || form.number().is_none());
    let bad_mail = Signal::derive(move || form.mail().is_none());
    let who = move || {
        if !form.with_account() {
            return view! {
                <TextField label=tr("cc-full-name") value=form.name error=wrong(no_name, "cc-needs-name") autocomplete="off" />
                <TextField label=tr("cc-student-id") value=form.student_id error=wrong(bad_number, "cc-bad-number")
                    inputmode="numeric" autocomplete="off" />
                {(!member).then(|| view! {
                    <TextField label=tr("cc-email") value=form.email kind="email" error=wrong(bad_mail, "cc-bad-email") autocomplete="off" />
                })}
            }
            .into_any();
        }
        match form.person.get() {
            Some(p) => view! {
                <div class="apl-who">
                    <span class="row-text">
                        <span class="t-body-strong">{p.name}</span>
                        {p.username.map(|u| view! { <span class="row-caption t-label-regular" dir="ltr">{format!("@{u}")}</span> })}
                    </span>
                    <Button label=tr("apl-add-other") kind=ButtonKind::Quiet disabled=form.busy
                        on_click=Callback::new(move |()| form.other_person()) />
                </div>
            }
            .into_any(),
            None => view! {
                <PersonSearch finder=form.finder label=tr("apl-add-who") help=tr("np-find-help") free=false open=form.open
                    on_pick=Callback::new(move |p: FoundPerson| form.person.set(Some(p))) on_enter=Callback::new(|_| ()) />
                {move || wrong(no_name, "cc-needs-person").get().map(|w| message("form-message-error", Icon::Alert, w))}
            }
            .into_any(),
        }
    };
    view! {
        <ChoiceGroup label=tr("cc-account") options=accounts value=form.account />
        {who}
    }
}

#[component]
pub fn AddSheet(
    form: AddForm,
    all: Signal<Certificates>,
    on_add: Callback<NewCertificate>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |key: &'static str| Signal::derive(move || t(ui.lang.get(), key, None));
    form.follow();
    let roles = Signal::derive(move || {
        let lang = ui.lang.get();
        ROLES
            .iter()
            .map(|r| (r.to_string(), role_name(lang, r)))
            .chain([("other".to_string(), t(lang, "cc-role-other", None))])
            .map(|(value, label)| SelectOption { value, label })
            .collect::<Vec<_>>()
    });
    let wrong = move |bad: Signal<bool>, key: &'static str| {
        Signal::derive(move || {
            (form.pressed.get() && bad.get()).then(|| t(ui.lang.get(), key, None))
        })
    };
    let no_role = Signal::derive(move || form.role.with(String::is_empty));
    let no_own = Signal::derive(move || form.own_role.with(|r| r.trim().is_empty()));
    let no_reason = Signal::derive(move || form.reason.with(|r| r.trim().is_empty()));
    // Someone who has one here already gets a second one: said, not refused.
    let already = move || {
        let lang = ui.lang.get();
        let person = form
            .person
            .with(|p| p.as_ref().map(|p| p.id.clone()))
            .filter(|_| form.with_account());
        let whose = form.whose();
        if whose.is_empty() {
            return None;
        }
        let (workshop, had) = all.with(|all| {
            let c = all.certificates.iter().find(|c| {
                c.state != Standing::Withdrawn
                    && match &person {
                        Some(p) => c.person.as_ref() == Some(p),
                        None => c.now.name.to_lowercase() == whose.to_lowercase(),
                    }
            });
            Some((all.name.clone(), c?.role.clone()))
        })?;
        let mut a = FluentArgs::new();
        a.set("name", whose);
        a.set("workshop", workshop);
        a.set("role", role_name(lang, &had));
        Some(message("", Icon::Alert, t(lang, "cc-already", Some(&a))))
    };
    let failed = move || {
        let mut a = FluentArgs::new();
        a.set("name", form.whose());
        a.set("code", form.failed.get()?);
        Some(message(
            "form-message-error",
            Icon::Alert,
            t(ui.lang.get(), "cc-not-added", Some(&a)),
        ))
    };
    let add = Callback::new(move |()| {
        if form.busy.get_untracked() {
            return;
        }
        form.pressed.set(true);
        form.failed.set(None);
        if let Some(new) = untrack(|| form.filled()) {
            on_add.run(new);
        }
    });
    view! {
        <Sheet open=form.open title=tr("apl-add") form=true wide=true
            actions=Box::new(move || view! {
                <div class="close-actions">
                    <Button label=tr("profile-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |()| form.open.set(false)) />
                    <Button label=tr("apl-add-yes") busy=form.busy on_click=add />
                </div>
            }.into_any())>
            <div class="wp apl-add">
                {failed}
                <WhoseFields form=form />
                {already}
                <Select label=tr("cc-as") options=roles value=form.role error=wrong(no_role, "cc-needs-role") />
                <Show when=move || form.role.with(|r| r == "other")>
                    <TextField label=tr("cc-own-role") value=form.own_role error=wrong(no_own, "cc-needs-role") />
                </Show>
                <TextField label=tr("cc-reason") value=form.reason error=wrong(no_reason, "cc-needs-reason") />
                <TextArea label=tr("cc-line") value=form.line helper=tr("cc-line-help") />
            </div>
        </Sheet>
    }
}

#[derive(Clone, Copy)]
pub struct WithdrawForm {
    pub open: RwSignal<bool>,
    /// Its id, and whose it is.
    pub of: RwSignal<(String, String)>,
    pub reason: RwSignal<String>,
    pub tell: RwSignal<bool>,
    pressed: RwSignal<bool>,
    pub busy: RwSignal<bool>,
    pub failed: RwSignal<Option<String>>,
}

impl WithdrawForm {
    pub fn new() -> Self {
        Self {
            open: RwSignal::new(false),
            of: RwSignal::new(Default::default()),
            reason: RwSignal::new(String::new()),
            tell: RwSignal::new(true),
            pressed: RwSignal::new(false),
            busy: RwSignal::new(false),
            failed: RwSignal::new(None),
        }
    }

    pub fn clear(&self) {
        self.open.set(false);
        self.reason.set(String::new());
        self.tell.set(true);
        self.pressed.set(false);
        self.busy.set(false);
        self.failed.set(None);
    }

    pub fn show(&self, id: String, name: String) {
        self.clear();
        self.of.set((id, name));
        self.open.set(true);
    }
}

#[component]
pub fn WithdrawSheet(form: WithdrawForm, on_withdraw: Callback<()>) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |key: &'static str| Signal::derive(move || t(ui.lang.get(), key, None));
    let title = Signal::derive(move || {
        let mut a = FluentArgs::new();
        a.set("name", form.of.with(|o| o.1.clone()));
        t(ui.lang.get(), "cc-withdraw-title", Some(&a))
    });
    let empty = move || form.reason.with(|r| r.trim().is_empty());
    let error = Signal::derive(move || {
        (form.pressed.get() && empty()).then(|| t(ui.lang.get(), "cc-needs-reason", None))
    });
    let failed = move || {
        let mut a = FluentArgs::new();
        a.set("code", form.failed.get()?);
        Some(message(
            "form-message-error",
            Icon::Alert,
            t(ui.lang.get(), "cc-not-withdrawn", Some(&a)),
        ))
    };
    let go = Callback::new(move |()| {
        form.pressed.set(true);
        form.failed.set(None);
        if !untrack(empty) && !form.busy.get_untracked() {
            on_withdraw.run(());
        }
    });
    view! {
        <Sheet open=form.open title=title form=true confirm_dialog=true
            actions=Box::new(move || view! {
                <div class="close-actions">
                    <Button label=tr("profile-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |()| form.open.set(false)) />
                    <Button label=tr("cc-withdraw") busy=form.busy on_click=go />
                </div>
            }.into_any())>
            <div class="ct-sheet">
                {failed}
                <p class="apl-sub t-body">{tr("cc-withdraw-line")}</p>
                <TextField label=tr("cc-reason") value=form.reason error=error />
                <div class="apl-switch">
                    <span class="t-body">{tr("cc-tell")}</span>
                    <Switch on=form.tell label=tr("cc-tell") />
                </div>
            </div>
        </Sheet>
    }
}

/// A line with its sign, quieter than a message: "Name on two lines".
pub fn small_note(words: String) -> impl IntoView {
    view! {
        <span class="apl-row-flag t-caption"><IconView icon=Icon::Alert size=14 /><span>{words}</span></span>
    }
}
