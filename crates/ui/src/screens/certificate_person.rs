//! One person's certificate beside its list (106:774, 106:1299): what it looks like, what can be
//! done with it and what happened to it. A workshop's certificates (P4.02) and the list of all
//! (P4.10) show the same.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::given::{Certificate, Member, Standing};

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, ListCard, ListRow, RowEnd};
use crate::i18n::t;
use crate::icons::Icon;
use crate::screens::application_status::moment;
use crate::screens::applications::message;
use crate::screens::certificate_forms::role_name;
use crate::screens::certificate_paper::CertificatePaper;
use crate::screens::certificates_confirm::{Look, Told, state_name, with};
use crate::screens::contacts::joined;

#[derive(Clone, Copy)]
pub struct PersonActs {
    pub on_decide: Callback<(Vec<String>, Standing)>,
    pub on_again: Callback<String>,
    /// Saves its PDF.
    pub on_pdf: Callback<String>,
    pub on_picture: Callback<(String, String)>,
    /// P4.03 and P4.09.
    pub on_fit: Callback<String>,
    pub on_edit: Callback<String>,
    /// P4.08 What the check page shows.
    pub on_check: Callback<String>,
}

/// Who made it, whether its name is the profile's, and what was decided.
pub fn history_rows(lang: Lang, c: &Certificate) -> Vec<(String, String)> {
    let by = |key: &str, who: &Option<String>| match who {
        Some(name) => with(lang, &format!("{key}-by"), &[("name", name.clone())]),
        None => t(lang, key, None),
    };
    let made = if c.auto {
        t(lang, "cc-made-auto", None)
    } else {
        by("cc-added", &c.made_by)
    };
    let mut rows = vec![(made, moment(lang, &c.made))];
    if let Some(name) = &c.profile_name {
        let same = name.trim() == c.now.name.trim();
        let said = if same {
            t(lang, "cc-name-matches", None)
        } else {
            with(lang, "cc-name-differs", &[("name", name.clone())])
        };
        rows.push((t(lang, "cc-name-checked", None), said));
    }
    if let Some(at) = &c.decided {
        let key = match c.state {
            Standing::Confirmed => "cc-confirmed",
            Standing::Held => "cc-held",
            Standing::Withdrawn => "cc-withdrawn",
            Standing::ToConfirm => "cc-put-back",
        };
        rows.push((by(key, &c.decided_by), moment(lang, at)));
    }
    if let Some(reason) = &c.reason {
        rows.push((t(lang, "cc-reason", None), reason.clone()));
    }
    rows
}

/// Rows of what and how, on one card.
pub fn facts(rows: Vec<(String, String)>) -> impl IntoView {
    view! {
        <dl class="cc-facts list-card">
            {rows.into_iter().map(|(what, how)| view! {
                <div class="cc-fact t-body">
                    <dt dir="auto">{what}</dt>
                    <dd dir="auto">{how}</dd>
                </div>
            }).collect_view()}
        </dl>
    }
}

pub fn member_rows(members: &[Member]) -> Vec<(String, String)> {
    members
        .iter()
        .map(|m| (m.name.clone(), m.student_id.clone().unwrap_or_default()))
        .collect()
}

#[derive(Clone, Copy)]
pub struct Beside {
    pub ui: Ui,
    pub look: Look,
    pub acts: PersonActs,
    pub offline: Signal<bool>,
}

impl Beside {
    fn tr(self, key: &'static str) -> Signal<String> {
        Signal::derive(move || t(self.ui.lang.get(), key, None))
    }

    /// What was just done, or didn't work.
    pub fn said(self) -> impl IntoView {
        let lang = self.ui.lang.get();
        let words = |t: &Told| {
            let mut a = FluentArgs::new();
            a.set("n", t.n);
            a.set("name", t.name.clone());
            a.set("code", t.code.clone());
            crate::i18n::t(lang, t.key, Some(&a))
        };
        view! {
            {self.look.done.get().map(|d| message("form-message-success", Icon::Check, words(&d)))}
            {self.look.failed.get().map(|d| message("form-message-error", Icon::Alert, words(&d)))}
        }
    }

    /// Hold and Confirm.
    pub fn decisions(self, c: &Certificate, may_confirm: bool) -> Option<impl IntoView + use<>> {
        let open = matches!(c.state, Standing::ToConfirm | Standing::Held);
        let (id, held) = (StoredValue::new(c.id.clone()), c.state == Standing::Held);
        (open && may_confirm).then(|| {
            let off = Signal::derive(move || {
                self.offline.get() || self.look.busy.with(Option::is_some)
            });
            let decide = move |to: Standing| {
                Callback::new(move |()| self.acts.on_decide.run((vec![id.get_value()], to)))
            };
            view! {
                {(!held).then(|| view! {
                    <Button label=self.tr("cc-hold") kind=ButtonKind::Secondary disabled=off on_click=decide(Standing::Held) />
                })}
                <Button label=self.tr("cc-confirm") disabled=off on_click=decide(Standing::Confirmed) />
            }
        })
    }

    pub fn pdf_button(self, c: &Certificate) -> impl IntoView + use<> {
        let id = StoredValue::new(c.id.clone());
        let busy = Signal::derive(move || {
            self.look
                .saving
                .with(|s| id.with_value(|id| s.as_ref() == Some(id)))
        });
        view! {
            <Button label=self.tr("cc-pdf") kind=ButtonKind::Quiet busy=busy disabled=self.offline
                on_click=Callback::new(move |()| self.acts.on_pdf.run(id.get_value())) />
        }
    }

    /// What its check page shows: whoever looks at certificates may read it.
    pub fn check_button(self, c: &Certificate) -> Option<impl IntoView + use<>> {
        let id = StoredValue::new(c.id.clone());
        (c.state != Standing::Withdrawn).then(|| {
            view! {
                <Button label=self.tr("ckp-title") kind=ButtonKind::Quiet disabled=self.offline
                    on_click=Callback::new(move |()| self.acts.on_check.run(id.get_value())) />
            }
        })
    }

    /// The ways to change it, on a PC.
    pub fn change_buttons(self, c: &Certificate, may_edit: bool) -> Option<impl IntoView + use<>> {
        let id = StoredValue::new(c.id.clone());
        (may_edit && c.state != Standing::Withdrawn).then(|| {
            view! {
                <Button label=self.tr("ce-fit") kind=ButtonKind::Quiet disabled=self.offline
                    on_click=Callback::new(move |()| self.acts.on_fit.run(id.get_value())) />
                <Button label=self.tr("ce-edit") kind=ButtonKind::Quiet disabled=self.offline
                    on_click=Callback::new(move |()| self.acts.on_edit.run(id.get_value())) />
            }
        })
    }

    /// The same on a phone (106:1299).
    pub fn change_rows(self, c: &Certificate, may_edit: bool) -> Option<impl IntoView + use<>> {
        let id = StoredValue::new(c.id.clone());
        (may_edit && c.state != Standing::Withdrawn && !self.offline.get()).then(|| {
            view! {
                <ListCard>
                    <ListRow title=self.tr("ce-fit") end=RowEnd::Chevron
                        on_click=Callback::new(move |()| self.acts.on_fit.run(id.get_value())) />
                    <ListRow title=self.tr("ce-edit") end=RowEnd::Chevron
                        on_click=Callback::new(move |()| self.acts.on_edit.run(id.get_value())) />
                    <ListRow title=self.tr("ckp-title") end=RowEnd::Chevron
                        on_click=Callback::new(move |()| self.acts.on_check.run(id.get_value())) />
                </ListCard>
            }
        })
    }

    /// Given already: what changed since, sending it again, taking it back.
    pub fn given(
        self,
        c: &Certificate,
        may_confirm: bool,
        withdraws: bool,
    ) -> Option<impl IntoView + use<>> {
        if c.state != Standing::Confirmed {
            return None;
        }
        let (look, offline) = (self.look, self.offline);
        let lang = self.ui.lang.get();
        let (id, name) = (
            StoredValue::new(c.id.clone()),
            StoredValue::new(c.now.name.clone()),
        );
        let changed = c.changed;
        let yourself = (c.person.is_none() && !c.of_team()).then(|| match &c.email {
            Some(m) => with(lang, "cc-send-yourself-to", &[("email", m.clone())]),
            None => t(lang, "cc-send-yourself", None),
        });
        Some(view! {
            {changed.then(|| message("", Icon::Alert, t(lang, "cc-changed", None)))}
            {yourself.map(|said| message("", Icon::Alert, said))}
            {(withdraws || changed && may_confirm).then(|| view! {
                <div class="apl-actions">
                    {withdraws.then(|| view! {
                        <Button label=self.tr("cc-withdraw") kind=ButtonKind::Quiet disabled=offline
                            on_click=Callback::new(move |()| { look.quiet(); look.withdraw.show(id.get_value(), name.get_value()); }) />
                    })}
                    {(changed && may_confirm).then(|| view! {
                        <Button label=self.tr("cc-again") kind=ButtonKind::Secondary disabled=offline busy=look.again_busy
                            on_click=Callback::new(move |()| self.acts.on_again.run(id.get_value())) />
                    })}
                </div>
            })}
        })
    }

    pub fn paper(self, c: &Certificate) -> impl IntoView + use<> {
        view! {
            <div class="cc-paper">
                <CertificatePaper id=c.id.clone() code=c.code.clone() now=c.now.clone()
                    pictures=self.look.pictures on_picture=self.acts.on_picture />
            </div>
        }
    }

    /// Who is in the team it is for (119:21588).
    pub fn members(self, c: &Certificate) -> Option<impl IntoView + use<>> {
        let lang = self.ui.lang.get();
        c.of_team().then(|| {
            view! {
                <h3 class="t-body-strong">{t(lang, "cc-members", None)}</h3>
                {facts(member_rows(&c.now.members))}
            }
        })
    }

    /// What an organiser did; and that it was taken back.
    pub fn what(self, c: &Certificate) -> Option<impl IntoView + use<>> {
        let lang = self.ui.lang.get();
        let said = [
            c.of_organiser().then(|| role_name(lang, &c.role)),
            (c.state == Standing::Withdrawn).then(|| state_name(lang, c.state)),
        ];
        let line = joined(lang, &[said[0].as_deref(), said[1].as_deref()]);
        (!line.is_empty()).then(|| view! { <p class="apl-sub t-body">{line}</p> })
    }
}
