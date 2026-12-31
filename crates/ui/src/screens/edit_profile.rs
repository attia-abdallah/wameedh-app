//! P0.19 Edit profile (Figma 32:4562 phone, 453:48218 PC; every state in en, ar, fr,
//! Night and Frostlight). Opened from Me. The photo, the full name, the email (changing it
//! sends a code to the new address: the P0.12 code screen), the username and phone, the
//! contact methods with a Public switch each (R70: off by default), then the other profile
//! questions, the locked ones read-only with "Locked. Ask an admin to change this."
//!
//! Everything waits for Save, which is off until something changed. LinkedIn and
//! Instagram are typed in a sheet (Add, or Change by tapping the row); Telegram is
//! linked by the bot (phase 2), so its row shows only once linked; GitHub is linked by
//! signing in to GitHub and copied from there (never typed). Messages sit under the
//! photo: saved, not saved (D-500), a photo's, offline, GitHub linked or refused (G-502;
//! G-409 when that GitHub account belongs to another Wameedh account).

use leptos::prelude::*;
use wameedh_supa::profile::{Contact, QuestionKind};

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, IconButton, Sheet, Switch, TextField};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::club_fields::{ClubFieldSheet, ClubFields, FromTheClub};
use crate::screens::complete_profile::{Field, Photo, link, local_phone, photo_row, question_view};
use fluent_bundle::FluentArgs;

/// The contact methods, in Figma's order.
pub const CONTACT_KINDS: [&str; 6] = [
    "phone",
    "email",
    "linkedin",
    "instagram",
    "telegram",
    "github",
];

/// One contact method on the screen.
#[derive(Clone, Copy)]
pub struct ContactField {
    pub kind: &'static str,
    pub value: RwSignal<Option<String>>,
    pub public: RwSignal<bool>,
}

impl ContactField {
    /// One row per method, from what the database holds (missing ones start empty and
    /// private).
    pub fn all(rows: &[Contact]) -> Vec<ContactField> {
        CONTACT_KINDS
            .iter()
            .map(|&kind| {
                let row = rows.iter().find(|r| r.kind == kind);
                ContactField {
                    kind,
                    value: RwSignal::new(row.and_then(|r| r.value.clone())),
                    public: RwSignal::new(row.is_some_and(|r| r.public)),
                }
            })
            .collect()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum EditState {
    #[default]
    Idle,
    Busy,
    Saved,
    /// D-500: the changes stay on the screen.
    NotSaved,
}

/// What came back from GitHub.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum Linked {
    #[default]
    None,
    /// Linked; the repository the person was added to, once projects exist (phase 3).
    Github(Option<String>),
    /// The error code: G-502, or G-409 for a GitHub account linked elsewhere.
    Refused(String),
}

/// Everything the person can change, and what was last saved (for the Save button).
#[derive(Clone)]
pub struct EditForm {
    pub name: RwSignal<String>,
    pub email: RwSignal<String>,
    /// The email the account has now (the contact row shows it).
    pub saved_email: RwSignal<String>,
    pub fields: Vec<Field>,
    pub contacts: Vec<ContactField>,
    baseline: RwSignal<String>,
}

impl EditForm {
    pub fn new(name: &str, email: &str, fields: Vec<Field>, contacts: Vec<ContactField>) -> Self {
        let form = Self {
            name: RwSignal::new(name.to_string()),
            email: RwSignal::new(email.to_string()),
            saved_email: RwSignal::new(email.to_string()),
            fields,
            contacts,
            baseline: RwSignal::new(String::new()),
        };
        form.mark_saved();
        form
    }

    /// Every value on the screen in one string (reactive).
    fn snapshot(&self) -> String {
        let mut out = format!("{}\u{1}{}", self.name.get().trim(), self.email.get().trim());
        for f in &self.fields {
            out.push('\u{1}');
            out.push_str(f.value.get().trim());
        }
        for c in &self.contacts {
            out.push_str(&format!("\u{1}{:?}{}", c.value.get(), c.public.get()));
        }
        out
    }

    /// What is on the screen is now what is saved.
    pub fn mark_saved(&self) {
        let now = untrack(|| self.snapshot());
        self.baseline.set(now);
    }

    /// The rows to write (methods that exist) and the typed ones to remove.
    pub fn contact_rows(&self) -> (Vec<Contact>, Vec<String>) {
        let has_phone = self.fields.iter().any(|f| {
            f.q.kind == QuestionKind::Phone && f.value.with_untracked(|v| !v.trim().is_empty())
        });
        let mut rows = Vec::new();
        let mut removed = Vec::new();
        for c in &self.contacts {
            let value = c.value.get_untracked();
            let public = c.public.get_untracked();
            let keep = match c.kind {
                "phone" => has_phone,
                "email" => true,
                _ => value.is_some(),
            };
            if keep {
                rows.push(Contact {
                    kind: c.kind.to_string(),
                    value: if matches!(c.kind, "phone" | "email") {
                        None
                    } else {
                        value
                    },
                    public,
                });
            } else if matches!(c.kind, "linkedin" | "instagram") {
                removed.push(c.kind.to_string());
            }
        }
        (rows, removed)
    }
}

/// "https://www.linkedin.com/in/amina-belkacem/?x" → "linkedin.com/in/amina-belkacem".
pub fn linkedin(input: &str) -> Option<String> {
    let s = input.trim();
    let s = s
        .strip_prefix("https://")
        .or_else(|| s.strip_prefix("http://"))
        .unwrap_or(s);
    let s = s.split(['?', '#']).next().unwrap_or("");
    let lower = s.to_ascii_lowercase();
    let at = lower.find("linkedin.com/in/")?;
    // Only "www." or a country ("fr.") may come before the domain.
    let before = &lower[..at];
    if !(before.is_empty() || before == "www." || (before.len() == 3 && before.ends_with('.'))) {
        return None;
    }
    let slug = s[at + "linkedin.com/in/".len()..].trim_end_matches('/');
    let ok = (2..=100).contains(&slug.len())
        && slug
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '%'));
    ok.then(|| format!("linkedin.com/in/{slug}"))
}

/// "@amina.makes", "instagram.com/amina.makes/" or "amina.makes" → "amina.makes".
pub fn instagram(input: &str) -> Option<String> {
    let s = input.trim();
    let s = s
        .strip_prefix("https://")
        .or_else(|| s.strip_prefix("http://"))
        .unwrap_or(s);
    let s = s.strip_prefix("www.").unwrap_or(s);
    let s = s.split(['?', '#']).next().unwrap_or("");
    let s = s
        .strip_prefix("instagram.com/")
        .unwrap_or(s)
        .trim_end_matches('/')
        .trim_start_matches('@');
    let ok = (1..=30).contains(&s.len())
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_'));
    ok.then(|| s.to_string())
}

/// How a contact's value reads in its row.
fn shown(kind: &str, value: &str) -> String {
    match kind {
        "instagram" | "telegram" => format!("@{value}"),
        _ => value.to_string(),
    }
}

/// The brand as it is written in sheet titles ("Add Instagram"), in every language.
fn brand(kind: &str) -> &'static str {
    match kind {
        "linkedin" => "LinkedIn",
        _ => "Instagram",
    }
}

#[component]
pub fn EditProfile(
    form: EditForm,
    photo: RwSignal<Photo>,
    state: RwSignal<EditState>,
    linked: RwSignal<Linked>,
    #[prop(into)] offline: Signal<bool>,
    on_save: Callback<()>,
    on_back: Callback<()>,
    on_link_github: Callback<()>,
    #[prop(optional)] on_photo: Option<Callback<web_sys::File>>,
    /// The fields admins fill in that the person sees.
    #[prop(optional)]
    club: Option<ClubFields>,
    /// Debug addresses: open the sheet for a kind with this typed (LinkedIn is checked,
    /// to show its error; Instagram starts public, as in Figma).
    #[prop(optional)]
    sample_sheet: Option<(&'static str, &'static str)>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |id: &'static str| Signal::derive(move || t(ui.lang.get(), id, None));

    let dirty = {
        let form = form.clone();
        Memo::new(move |_| form.snapshot() != form.baseline.get())
    };
    // Changing something again takes the "Saved" away.
    Effect::new(move |_| {
        if dirty.get() && state.get_untracked() == EditState::Saved {
            state.set(EditState::Idle);
        }
    });
    let busy = Signal::derive(move || state.get() == EditState::Busy);
    let name = form.name;
    let sending = form.fields.clone();
    let can_save = Signal::derive(move || {
        dirty.get()
            && !offline.get()
            && !sending.iter().any(Field::waits)
            && name.with(|n| !n.trim().is_empty())
    });

    // The message under the photo; true when it is an error.
    let message = move || -> Option<(Icon, &'static str, String)> {
        let lang = ui.lang.get();
        if state.get() == EditState::NotSaved {
            return Some((Icon::Alert, "error", t(lang, "edit-not-saved", None)));
        }
        let mut a = FluentArgs::new();
        match photo.get() {
            Photo::TooBig(n, size) => {
                a.set("name", n);
                a.set("size", size);
                return Some((Icon::Alert, "error", t(lang, "profile-photo-big", Some(&a))));
            }
            Photo::WrongType(n) => {
                a.set("name", n);
                return Some((
                    Icon::Alert,
                    "error",
                    t(lang, "profile-photo-type", Some(&a)),
                ));
            }
            Photo::Failed(n, code) => {
                a.set("name", n);
                a.set("code", code);
                return Some((
                    Icon::Alert,
                    "error",
                    t(lang, "profile-photo-failed", Some(&a)),
                ));
            }
            _ => {}
        }
        if let Linked::Refused(code) = linked.get() {
            a.set("code", code);
            return Some((
                Icon::Alert,
                "error",
                t(lang, "edit-github-refused", Some(&a)),
            ));
        }
        if offline.get() {
            return Some((Icon::Offline, "", t(lang, "edit-offline", None)));
        }
        if state.get() == EditState::Saved {
            return Some((Icon::Check, "success", t(lang, "edit-saved", None)));
        }
        if let Linked::Github(repo) = linked.get() {
            let text = match repo {
                Some(r) => {
                    a.set("repo", r);
                    t(lang, "edit-github-linked-repo", Some(&a))
                }
                None => t(lang, "edit-github-linked", None),
            };
            return Some((Icon::Check, "success", text));
        }
        None
    };

    // The sheet for LinkedIn and Instagram.
    let sheet_open = RwSignal::new(false);
    let sheet_kind = RwSignal::new("instagram");
    let sheet_adding = RwSignal::new(true);
    let sheet_value = RwSignal::new(String::new());
    let sheet_public = RwSignal::new(false);
    let sheet_error = RwSignal::new(None::<String>);
    let contacts = form.contacts.clone();
    let open_sheet = Callback::new(move |kind: &'static str| {
        let Some(c) = contacts.iter().find(|c| c.kind == kind) else {
            return;
        };
        let value = c.value.get_untracked();
        sheet_kind.set(kind);
        sheet_adding.set(value.is_none());
        sheet_value.set(value.map(|v| shown(kind, &v)).unwrap_or_default());
        sheet_public.set(c.public.get_untracked());
        sheet_error.set(None);
        sheet_open.set(true);
    });
    Effect::new(move |prev: Option<String>| {
        let now = sheet_value.get();
        if prev.is_some_and(|p| p != now) {
            sheet_error.set(None);
        }
        now
    });
    let contacts = form.contacts.clone();
    let confirm_sheet = Callback::new(move |_| {
        let kind = sheet_kind.get_untracked();
        let Some(c) = contacts.iter().find(|c| c.kind == kind) else {
            return;
        };
        let typed = sheet_value.get_untracked();
        let value = if typed.trim().is_empty() {
            None
        } else {
            let v = if kind == "linkedin" {
                linkedin(&typed)
            } else {
                instagram(&typed)
            };
            match v {
                Some(v) => Some(v),
                None => {
                    let id = if kind == "linkedin" {
                        "edit-linkedin-bad"
                    } else {
                        "edit-instagram-bad"
                    };
                    sheet_error.set(Some(t(ui.lang.get_untracked(), id, None)));
                    return;
                }
            }
        };
        if sheet_adding.get_untracked() {
            c.public.set(sheet_public.get_untracked());
        }
        c.value.set(value);
        sheet_open.set(false);
    });
    if let Some((kind, typed)) = sample_sheet.filter(|(k, _)| !k.is_empty()) {
        open_sheet.run(kind);
        sheet_value.set(typed.to_string());
        if kind == "instagram" {
            sheet_public.set(true);
        } else {
            set_timeout(
                move || confirm_sheet.run(()),
                std::time::Duration::from_millis(50),
            );
        }
    }
    let sheet_title = Signal::derive(move || {
        let mut a = FluentArgs::new();
        a.set("what", brand(sheet_kind.get()));
        let id = if sheet_adding.get() {
            "edit-add-title"
        } else {
            "edit-change-title"
        };
        t(ui.lang.get(), id, Some(&a))
    });
    let sheet_label = Signal::derive(move || {
        let id = if sheet_kind.get() == "linkedin" {
            "edit-linkedin-label"
        } else {
            "edit-instagram-label"
        };
        t(ui.lang.get(), id, None)
    });
    let sheet_button = Signal::derive(move || {
        t(
            ui.lang.get(),
            if sheet_adding.get() {
                "edit-add"
            } else {
                "edit-save"
            },
            None,
        )
    });

    // The fields.
    let username = form
        .fields
        .iter()
        .find(|f| f.q.kind == QuestionKind::Username)
        .cloned();
    let phone = form
        .fields
        .iter()
        .find(|f| f.q.kind == QuestionKind::Phone)
        .cloned();
    let phone_value = phone.as_ref().map(|f| f.value);
    let label_of = move |f: &Field| {
        let words = f.q.label.clone();
        Signal::derive(move || words.get(ui.lang.get().tag()).to_string())
    };
    let username_view = username.map(|f| {
        let label = label_of(&f);
        let error: Signal<Option<String>> = f.error.into();
        view! { <TextField label=label value=f.value error=error autocomplete="username" /> }
    });
    let phone_view = phone.map(|f| {
        let label = label_of(&f);
        let error: Signal<Option<String>> = f.error.into();
        view! {
            <TextField label=label value=f.value error=error helper=tr("edit-phone-hint")
                kind="tel" inputmode="tel" autocomplete="tel" />
        }
    });
    let locked_note = tr("edit-locked");
    let questions = link(form.fields.clone())
        .into_iter()
        .filter(|f| {
            !matches!(
                f.q.kind,
                QuestionKind::Photo | QuestionKind::Username | QuestionKind::Phone
            )
        })
        .map(|f| question_view(f, photo, on_photo, ui.lang, false, locked_note))
        .collect_view();

    // The contact rows.
    let rows = form
        .contacts
        .iter()
        .copied()
        .map(|c| {
            let kind = c.kind;
            let title = tr(match kind {
                "phone" => "contact-phone",
                "email" => "contact-email",
                "linkedin" => "contact-linkedin",
                "instagram" => "contact-instagram",
                "telegram" => "contact-telegram",
                _ => "contact-github",
            });
            let saved_email = form.saved_email;
            let caption = Signal::derive(move || match kind {
                "phone" => phone_value
                    .map(|v| v.get().trim().to_string())
                    .filter(|v| !v.is_empty())
                    .map(|v| local_phone(&v)),
                "email" => Some(saved_email.get()).filter(|e| !e.is_empty()),
                _ => c.value.get().map(|v| shown(kind, &v)),
            });
            let shows = move || match kind {
                "phone" | "email" | "linkedin" | "instagram" | "github" => {
                    kind != "phone" || caption.with(Option::is_some)
                }
                // Telegram is linked by the bot (phase 2): no row until then.
                _ => caption.with(Option::is_some),
            };
            let typed = matches!(kind, "linkedin" | "instagram");
            let switch_label = Signal::derive(move || format!("{}: {}", t(ui.lang.get(), "edit-public", None), title.get()));
            view! {
                <Show when=shows>
                    <div class="contact-row">
                        {move || {
                            let text = view! {
                                <span class="t-body contact-title">{title}</span>
                                {move || caption.get().map(|v| view! { <span class="t-caption contact-value" dir="ltr">{v}</span> })}
                                // Who sees it, said next to the switch that decides it (12 Dec).
                                {move || caption.with(Option::is_some).then(|| view! {
                                    <span class="t-caption contact-value">
                                        {move || t(ui.lang.get(), if c.public.get() { "edit-on-profile" } else { "edit-admins-only" }, None)}
                                    </span>
                                })}
                            };
                            if typed && caption.with(Option::is_some) {
                                view! {
                                    <button type="button" class="contact-text contact-text-button"
                                        on:click=move |_| open_sheet.run(kind)>{text}</button>
                                }.into_any()
                            } else {
                                view! { <span class="contact-text">{text}</span> }.into_any()
                            }
                        }}
                        {move || {
                            if caption.with(Option::is_some) {
                                view! { <Switch on=c.public label=switch_label /> }.into_any()
                            } else if kind == "github" {
                                view! { <Button label=tr("edit-link") kind=ButtonKind::Quiet disabled=offline on_click=on_link_github /> }.into_any()
                            } else {
                                view! { <Button label=tr("edit-add") kind=ButtonKind::Quiet on_click=Callback::new(move |_| open_sheet.run(kind)) /> }.into_any()
                            }
                        }}
                    </div>
                </Show>
            }
        })
        .collect_view();

    let save = move || {
        if can_save.get_untracked() && !busy.get_untracked() {
            on_save.run(());
        }
    };
    let photo_label = tr("profile-photo");
    let (name_signal, email_signal) = (form.name, form.email);

    view! {
        <div class="edit">
            <nav class="auth-nav edit-nav">
                <IconButton icon=Icon::Back label=tr("go-back") on_click=on_back />
            </nav>
            <form class="edit-body" novalidate on:submit=move |ev| { ev.prevent_default(); save() }>
                <div class="edit-column">
                    <h1 class="edit-title t-large-title">{tr("edit-title")}</h1>
                    {photo_row(photo_label, photo, on_photo, ui.lang)}
                    {move || message().map(|(icon, kind, text)| view! {
                        <p class="form-message t-label-regular"
                            class:form-message-error=kind == "error"
                            class:form-message-success=kind == "success"
                            role=if kind == "error" { "alert" } else { "status" }>
                            <IconView icon=icon size=18 />
                            <span>{text}</span>
                        </p>
                    })}
                    <TextField label=tr("edit-name") value=name_signal autocomplete="name" />
                    <TextField label=tr("edit-email") value=email_signal helper=tr("edit-email-hint")
                        kind="email" inputmode="email" autocomplete="email" />
                    {username_view}
                    {phone_view}
                    <section class="contact" aria-label=move || t(ui.lang.get(), "edit-contact", None)>
                        <div class="contact-head t-label">
                            <span>{tr("edit-contact")}</span>
                        </div>
                        <div class="contact-rows">{rows}</div>
                    </section>
                    {questions}
                    {club.map(|club| view! { <FromTheClub club=club offline=offline /> })}
                    <div class="edit-save">
                        <Button label=tr("edit-save") busy=busy disabled=Signal::derive(move || !can_save.get()) submit=true />
                    </div>
                </div>
            </form>
            {club.map(|club| view! { <ClubFieldSheet club=club /> })}
            <Sheet open=sheet_open title=sheet_title form=true
                actions=Box::new(move || view! {
                    <Button label=tr("edit-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |_| sheet_open.set(false)) />
                    <Button label=sheet_button on_click=confirm_sheet />
                }.into_any())>
                <TextField label=sheet_label value=sheet_value error=Signal::derive(move || sheet_error.get())
                    autocomplete="off" />
                <Show when=move || sheet_adding.get()>
                    <div class="list-card sheet-switch">
                        <div class="row">
                            <span class="row-text"><span class="row-title t-body">{tr("edit-public")}</span></span>
                            <Switch on=sheet_public label=tr("edit-public") />
                        </div>
                    </div>
                </Show>
            </Sheet>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linkedin_links_are_tidied() {
        assert_eq!(
            linkedin("https://www.linkedin.com/in/amina-belkacem/?trk=x").as_deref(),
            Some("linkedin.com/in/amina-belkacem")
        );
        assert_eq!(
            linkedin("fr.linkedin.com/in/amina").as_deref(),
            Some("linkedin.com/in/amina")
        );
        assert_eq!(linkedin("amina belkacem"), None);
        assert_eq!(linkedin("evil.com/linkedin.com/in/amina"), None);
    }

    #[test]
    fn instagram_takes_a_link_or_a_name() {
        assert_eq!(instagram("@amina.makes").as_deref(), Some("amina.makes"));
        assert_eq!(
            instagram("https://www.instagram.com/amina.makes/").as_deref(),
            Some("amina.makes")
        );
        assert_eq!(instagram("amina makes"), None);
    }
}
