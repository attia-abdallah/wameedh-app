//! What a paper's buttons open (P7.08): updating its status with what they said and the
//! answer's scan (292:43358, PC 1032:91675), a reminder to copy or to open in one's own mail
//! app (1032:92795, 1032:91764), and deleting it (1032:92847, 1032:91853). Nothing is sent by
//! the app.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::papers::{Paper, Scan, Status};

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, ChoiceMenu, IconButton, Sheet, TextArea};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::contacts::{day, joined, whole};
use crate::screens::paper_form::Form;
use crate::screens::paper_scans::{Pages, PagesField, ScanView, SendPage, Shots, Viewer};
use crate::screens::people::title_name;

#[derive(Clone, Copy)]
pub struct Doing {
    pub form: Form,
    pub viewer: Viewer,
    /// The paper the sheets are about.
    pub of: RwSignal<Paper>,
    remind_open: RwSignal<bool>,
    reminder: RwSignal<String>,
    copied: RwSignal<bool>,
    pub update_open: RwSignal<bool>,
    pub status: RwSignal<Status>,
    pub said: RwSignal<String>,
    pub pages: Pages,
    pub update_saving: RwSignal<bool>,
    pub update_failed: RwSignal<Option<String>>,
    pub delete_open: RwSignal<bool>,
    pub deleting: RwSignal<bool>,
    pub delete_failed: RwSignal<Option<String>>,
    /// The paper its PDF is being made of, and the code when it wasn't.
    pub pdf_going: RwSignal<Option<String>>,
    pub pdf_failed: RwSignal<Option<(String, String)>>,
}

impl Doing {
    pub fn new() -> Self {
        Self {
            form: Form::new(),
            viewer: Viewer::new(),
            of: RwSignal::new(Paper::default()),
            remind_open: RwSignal::new(false),
            reminder: RwSignal::new(String::new()),
            copied: RwSignal::new(false),
            update_open: RwSignal::new(false),
            status: RwSignal::new(Status::Waiting),
            said: RwSignal::new(String::new()),
            pages: Pages::new(),
            update_saving: RwSignal::new(false),
            update_failed: RwSignal::new(None),
            delete_open: RwSignal::new(false),
            deleting: RwSignal::new(false),
            delete_failed: RwSignal::new(None),
            pdf_going: RwSignal::new(None),
            pdf_failed: RwSignal::new(None),
        }
    }

    /// Another account signed in: nothing of the last one stays.
    pub fn clear(&self) {
        self.form.end();
        for open in [self.remind_open, self.update_open, self.delete_open] {
            open.set(false);
        }
        self.viewer.open.set(None);
        self.answered();
        self.of.set(Paper::default());
    }

    /// Nothing of the answer that was being written stays.
    pub fn answered(&self) {
        self.said.set(String::new());
        self.pages.empty();
        self.update_failed.set(None);
    }

    fn about(&self, p: &Paper) {
        if self.of.with_untracked(|o| o.id != p.id) {
            self.give_up();
        }
        self.of.set(p.clone());
    }

    /// The answer isn't saved: its scans go to the trash.
    fn give_up(&self) {
        let sent = untrack(|| self.pages.written());
        self.pages
            .loose
            .update(|l| l.extend(sent.into_iter().map(|s| s.id)));
        self.answered();
    }

    /// Half written, an answer stays for its paper only.
    pub fn update(&self, p: &Paper) {
        let going = self.of.with_untracked(|o| o.id == p.id)
            && untrack(|| self.pages.count() > 0 || !self.said.get().trim().is_empty());
        self.about(p);
        if !going {
            self.status.set(p.status.unwrap_or(Status::Waiting));
        }
        self.update_open.set(true);
    }

    pub fn remind(&self, lang: Lang, p: &Paper, me: Option<&str>, this_year: i32) {
        self.about(p);
        self.reminder.set(reminder(lang, p, me, this_year));
        self.copied.set(false);
        self.remind_open.set(true);
    }

    pub fn delete(&self, p: &Paper) {
        self.about(p);
        self.delete_failed.set(None);
        self.delete_open.set(true);
    }
}

/// What the section does when it is asked.
#[derive(Clone, Copy)]
pub struct Acts {
    /// The form, as written.
    pub on_save: Callback<()>,
    pub on_send: SendPage,
    pub on_update: Callback<()>,
    pub on_delete: Callback<()>,
    /// Saves one scan on this device.
    pub on_download: Callback<String>,
    /// Makes one PDF of a paper's pages.
    pub on_pdf: Callback<Paper>,
    /// The name of whoever is signed in, under a reminder.
    pub me: Signal<Option<String>>,
}

/// "Hello, on Mon 7 Dec we handed in this request…": a start, to change as they like.
fn reminder(lang: Lang, p: &Paper, me: Option<&str>, this_year: i32) -> String {
    let mut a = FluentArgs::new();
    a.set("day", day(lang, &p.day, this_year));
    // A title that ends with a shortened day has its full stop already.
    let title = p.title.trim_end_matches('.').to_string();
    a.set("title", title);
    let title = p
        .title_name
        .as_deref()
        .filter(|_| me.is_some() && p.by.as_deref() == me)
        .map(|n| title_name(lang, p.title_builtin.as_deref(), n));
    let club = t(lang, "of-club", None);
    a.set("name", joined(lang, &[me, title.as_deref(), Some(&club)]));
    t(lang, "of-reminder", Some(&a)).replace(['\u{2068}', '\u{2069}'], "")
}

/// The reminder in the person's own mail app, with nobody it goes to: they choose.
fn mail(subject: &str, body: &str) -> String {
    let said = |s: &str| String::from(js_sys::encode_uri_component(&s.replace('\n', "\r\n")));
    format!("mailto:?subject={}&body={}", said(subject), said(body))
}

fn failure(lang: Lang, key: &'static str, code: Option<String>) -> Option<impl IntoView> {
    let mut a = FluentArgs::new();
    a.set("code", whole(&code?));
    Some(view! {
        <p class="form-message form-message-error t-label-regular" role="alert">
            <IconView icon=Icon::Alert size=18 />
            <span>{t(lang, key, Some(&a))}</span>
        </p>
    })
}

/// That its PDF is being made, or wasn't.
#[component]
pub fn PdfLine(doing: Doing, id: String) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let one = id.clone();
    let going = move || {
        doing
            .pdf_going
            .with(|g| g.as_ref() == Some(&one))
            .then(|| {
                view! {
                    <p class="form-message t-label-regular" role="status">
                        <IconView icon=Icon::Alert size=18 />
                        <span>{t(ui.lang.get(), "of-pdf-going", None)}</span>
                    </p>
                }
            })
    };
    view! {
        {going}
        {move || {
            let code = doing.pdf_failed.get().filter(|(p, _)| *p == id).map(|f| f.1);
            failure(ui.lang.get(), "of-pdf-failed", code)
        }}
    }
}

/// The ⋯ of a paper (1032:91586, 1032:92743): on a phone the reminder is here too.
#[component]
pub fn PaperMore(
    paper: Paper,
    phone: bool,
    doing: Doing,
    acts: Acts,
    this_year: i32,
    #[prop(into)] offline: Signal<bool>,
    /// The options open (debug page only).
    #[prop(optional)]
    start: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let lang = ui.lang.get_untracked();
    let open = RwSignal::new(start);
    let mut a = FluentArgs::new();
    a.set("name", paper.title.clone());
    let label = t(lang, "pq-more", Some(&a));
    let pages = !paper.scans.is_empty() && paper.scans.iter().all(Scan::picture);
    let waits = paper.status == Some(Status::Waiting);
    let choices: Vec<_> = [
        ("of-remind", phone && waits),
        ("ct-edit", true),
        ("of-pdf", pages),
        ("ct-delete", true),
    ]
    .into_iter()
    .filter(|c| c.1)
    .map(|(k, _)| (k.to_string(), t(lang, k, None)))
    .collect();
    let title = paper.title.clone();
    let pick = Callback::new(move |k: String| match k.as_str() {
        "of-remind" => doing.remind(
            lang,
            &paper,
            acts.me.get_untracked().as_deref(),
            this_year,
        ),
        "ct-edit" => doing.form.edit(&paper),
        "of-pdf" => acts.on_pdf.run(paper.clone()),
        _ => doing.delete(&paper),
    });
    view! {
        <span class="menu-anchor wo-more ct-more">
            <IconButton icon=Icon::More label=label disabled=offline
                on_click=Callback::new(move |_| open.update(|o| *o = !*o)) />
            <ChoiceMenu title=title value=RwSignal::new(String::new()) open=open
                phone=Signal::stored(phone) options=Signal::stored(choices) on_pick=pick />
        </span>
    }
}

#[component]
pub fn PaperSheets(
    doing: Doing,
    acts: Acts,
    shots: Shots,
    phone: bool,
    #[prop(into)] offline: Signal<bool>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |id: &'static str| Signal::derive(move || t(ui.lang.get(), id, None));
    let pages = doing.pages;

    let copy = Callback::new(move |_| {
        let text = doing.reminder.get_untracked();
        leptos::task::spawn_local(async move {
            let write = window().navigator().clipboard().write_text(&text);
            if wasm_bindgen_futures::JsFuture::from(write).await.is_ok() {
                doing.copied.set(true);
            }
        });
    });
    // Changed after it was copied: it can be copied again.
    Effect::new(move |_| {
        doing.reminder.track();
        doing.copied.set(false);
    });
    let copy_label = Signal::derive(move || {
        let key = if doing.copied.get() {
            "of-copied"
        } else {
            "of-copy"
        };
        t(ui.lang.get(), key, None)
    });
    let href = move || {
        doing
            .of
            .with(|p| doing.reminder.with(|r| mail(&p.title, r)))
    };

    let statuses = move || {
        let one = move |s: Status, label: &'static str| {
            let on = move || doing.status.get() == s;
            view! {
                <button type="button" role="radio" class="choice-option t-label" class:choice-chosen=on
                    aria-checked=move || on().to_string() on:click=move |_| doing.status.set(s)>{tr(label)}</button>
            }
        };
        view! {
            <div class="choice ct-kinds" role="radiogroup" aria-label=tr("of-status")>
                {one(Status::Waiting, "of-waiting")}
                {one(Status::Accepted, "of-accepted")}
                {one(Status::Refused, "of-refused")}
            </div>
        }
    };
    let save = Callback::new(move |_| {
        if untrack(|| pages.failed()).is_none() {
            // With a scan on its way it is saved once it is there.
            pages.waits.set(true);
        }
    });
    Effect::new(move |_| {
        if pages.waits.get() && pages.going() == 0 {
            pages.waits.set(false);
            if pages.failed().is_some() {
                return;
            }
            let same = doing.of.with_untracked(|p| p.status) == Some(doing.status.get_untracked());
            let nothing = untrack(|| pages.count() == 0 && doing.said.get().trim().is_empty());
            if same && nothing {
                doing.update_open.set(false);
            } else {
                acts.on_update.run(());
            }
        }
    });
    let busy = Signal::derive(move || doing.update_saving.get() || pages.waits.get());
    let save_button = move || {
        view! { <Button label=tr("profile-save") busy=busy disabled=offline on_click=save /> }
    };

    let goes = Signal::derive(move || {
        let (scans, happened) = doing.of.with(|p| {
            let answers = p.updates.iter().any(|u| !u.scans.is_empty());
            (!p.scans.is_empty() || answers, !p.updates.is_empty())
        });
        let key = match (scans, happened) {
            (true, true) => "of-delete-all",
            (true, false) => "of-delete-scans",
            (false, true) => "of-delete-happened",
            (false, false) => "of-delete-only",
        };
        t(ui.lang.get(), key, None)
    });
    view! {
        <Sheet open=doing.update_open title=tr("of-update") form=true wide=true
            actions=Box::new(move || if phone {
                view! { <span class="ct-wide-action">{save_button()}</span> }.into_any()
            } else {
                view! {
                    <Button label=tr("profile-cancel") kind=ButtonKind::Quiet disabled=busy
                        on_click=Callback::new(move |_| {
                            doing.give_up();
                            doing.update_open.set(false);
                        }) />
                    {save_button()}
                }.into_any()
            })>
            <div class="ct-sheet of-answer">
                {move || failure(ui.lang.get(), "of-not-saved", doing.update_failed.get())}
                {statuses}
                <TextArea label=tr("of-said") value=doing.said />
                <PagesField pages=pages shots=shots phone=phone offline=offline on_send=acts.on_send one_way=true />
            </div>
        </Sheet>
        <Sheet open=doing.remind_open title=tr("of-remind") form=true wide=true
            actions=Box::new(move || view! {
                {(!phone).then(|| view! {
                    <Button label=tr("profile-cancel") kind=ButtonKind::Quiet
                        on_click=Callback::new(move |_| doing.remind_open.set(false)) />
                })}
                <Button label=copy_label kind=ButtonKind::Secondary on_click=copy />
                <a class="btn btn-primary t-label" href=href><span class="btn-face">{tr("of-mail")}</span></a>
            }.into_any())>
            <div class="ct-sheet of-reminder">
                <TextArea label=tr("of-reminder-label") value=doing.reminder />
            </div>
        </Sheet>
        <Sheet open=doing.delete_open title=tr("of-delete-ask") body=goes form=true confirm_dialog=true
            actions=Box::new(move || view! {
                <Button label=tr("ct-keep") kind=ButtonKind::Quiet disabled=doing.deleting
                    on_click=Callback::new(move |_| doing.delete_open.set(false)) />
                <Button label=tr("pq-delete") kind=ButtonKind::Destructive busy=doing.deleting
                    on_click=acts.on_delete />
            }.into_any())>
            {move || failure(ui.lang.get(), "ct-not-deleted", doing.delete_failed.get())}
        </Sheet>
        <ScanView viewer=doing.viewer shots=shots phone=phone offline=offline on_download=acts.on_download />
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reminder_says_what_was_handed_in_and_who_asks() {
        let p = Paper {
            title: "Guests, mar. 15 déc.".into(),
            day: "2026-12-07".into(),
            by: Some("Lina Saadi".into()),
            title_name: Some("Secretary".into()),
            title_builtin: Some("secretary".into()),
            ..Paper::default()
        };
        let said = reminder(Lang::Fr, &p, Some("Lina Saadi"), 2026);
        assert!(said.contains("Guests, mar. 15 déc. Nous"), "{said}");
        assert!(said.ends_with("Lina Saadi, Secrétaire, club scientifique Wameedh"), "{said}");
        // Someone else asks: the title is the sender's, not theirs.
        let said = reminder(Lang::En, &p, Some("Rami Ziani"), 2026);
        assert!(said.ends_with("Rami Ziani, Wameedh Scientific Club"), "{said}");
    }
}
