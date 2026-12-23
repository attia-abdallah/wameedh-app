//! P1.04 Apply. With questions (phone 56:2224, PC 140:8864 in the pane beside the list):
//! "Apply to Embedded Systems", what comes from the profile, the questions, Send
//! application. Without (56:2183): a sheet over the workshop page with its sessions and
//! room, and one tap. States: answers that need a look (56:2289), a file uploading
//! (56:2365: Send waits), sending (56:2433), offline (140:8723: the answers stay), closed
//! while filling it in (140:8794: the waiting list instead), sent (140:8657).

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::workshops::{FormQuestion, WorkshopPage};

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, IconButton, Sheet, SkeletonRow, StateBlock};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::apply_form::{Answers, ApplyQuestions};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApplyState {
    Loading,
    /// The questions didn't load.
    Error(String),
    Asking,
    Sending,
    NotSent(String),
    /// Closed at 18:00, meanwhile; nothing was sent.
    Closed(String),
    Sent,
    Waiting,
}

/// Everything Apply holds; it outlives the page, so answers stay when going back.
#[derive(Clone, Copy)]
pub struct ApplyForm {
    pub open: RwSignal<bool>,
    pub state: RwSignal<ApplyState>,
    pub questions: RwSignal<Vec<FormQuestion>>,
    pub answers: Answers,
    /// Joining the waiting list of a full workshop.
    pub waiting: RwSignal<bool>,
}

impl ApplyForm {
    pub fn new(answers: Answers) -> Self {
        Self {
            open: RwSignal::new(false),
            state: RwSignal::new(ApplyState::Loading),
            questions: RwSignal::new(Vec::new()),
            answers,
            waiting: RwSignal::new(false),
        }
    }
    /// The form as a page; without questions it's the one-tap sheet until it's sent.
    pub fn as_page(&self) -> bool {
        self.open.get()
            && match self.state.get() {
                ApplyState::Loading | ApplyState::Error(_) => true,
                ApplyState::Sent | ApplyState::Waiting => true,
                _ => self.questions.with(|q| !q.is_empty()),
            }
    }
    /// Marks what needs a look; true when it can be sent.
    pub fn check(&self) -> bool {
        let missing = self
            .questions
            .with_untracked(|q| self.answers.unanswered(q));
        self.answers.missing.set(missing);
        self.needs_look() == 0
    }
    fn needs_look(&self) -> usize {
        self.answers.missing.with(Vec::len) + self.answers.refused.with(Vec::len)
    }
}

/// "Thu 10, Sun 13 and Tue 15 Dec" in Figma; every day in full past one month.
pub fn days_line(lang: Lang, p: &WorkshopPage) -> Option<String> {
    let mut days: Vec<String> = p
        .sessions
        .iter()
        .filter_map(|s| s.day.as_deref().and_then(Day::parse))
        .map(|d| d.short_with_weekday(lang))
        .collect();
    days.dedup();
    let last = days.pop()?;
    if days.is_empty() {
        return Some(last);
    }
    let mut a = FluentArgs::new();
    a.set("a", days.join(if lang == Lang::Ar { "، " } else { ", " }));
    a.set("b", last);
    Some(t(lang, "ap-and", Some(&a)))
}

fn named(lang: Lang, key: &str, name: &str) -> String {
    let mut a = FluentArgs::new();
    a.set("name", name.to_string());
    t(lang, key, Some(&a))
}

/// The note over the questions, or in the one-tap sheet.
#[component]
fn Note(form: ApplyForm, #[prop(into)] offline: Signal<bool>) -> impl IntoView {
    let ui = expect_context::<Ui>();
    move || {
        let lang = ui.lang.get();
        let error = |text: String| {
            view! {
                <p class="form-message form-message-error t-label-regular" role="alert">
                    <IconView icon=Icon::Alert size=18 /><span>{text}</span>
                </p>
            }
            .into_any()
        };
        if let ApplyState::Closed(at) = form.state.get() {
            let mut a = FluentArgs::new();
            a.set("time", at);
            return Some(error(t(lang, "ap-closed", Some(&a))));
        }
        if offline.get() {
            return Some(
                view! {
                    <p class="form-message t-label-regular" role="status">
                        <IconView icon=Icon::Offline size=18 /><span>{t(lang, "ap-offline", None)}</span>
                    </p>
                }
                .into_any(),
            );
        }
        if let ApplyState::NotSent(code) = form.state.get() {
            let mut a = FluentArgs::new();
            a.set("code", code);
            return Some(error(t(lang, "ap-not-sent", Some(&a))));
        }
        None
    }
}

/// "2 answers need a look before sending": what Send found, and refused files.
#[component]
fn Look(form: ApplyForm) -> impl IntoView {
    let ui = expect_context::<Ui>();
    move || {
        let n = form.needs_look();
        (n > 0).then(|| {
            let mut a = FluentArgs::new();
            a.set("n", n);
            view! {
                <p class="form-message form-message-error t-label-regular" role="alert">
                    <IconView icon=Icon::Alert size=18 />
                    <span>{t(ui.lang.get(), "ap-look", Some(&a))}</span>
                </p>
            }
        })
    }
}

/// Send application, or Join the waiting list once it closed or was full.
#[component]
fn SendButton(
    form: ApplyForm,
    #[prop(into)] offline: Signal<bool>,
    #[prop(into)] one_tap: Signal<bool>,
    /// True joins the waiting list.
    on_send: Callback<bool>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let waits = move || form.waiting.get() || matches!(form.state.get(), ApplyState::Closed(_));
    let label = Signal::derive(move || {
        let key = match (waits(), one_tap.get()) {
            (true, _) => "wpg-join-waiting",
            (false, true) => "wpg-apply",
            (false, false) => "ap-send",
        };
        t(ui.lang.get(), key, None)
    });
    let busy = Signal::derive(move || form.state.get() == ApplyState::Sending);
    let disabled = Signal::derive(move || offline.get() || form.answers.uploading.get() > 0);
    view! {
        <Button label=label busy=busy disabled=disabled on_click=Callback::new(move |_| {
            if form.state.get_untracked() != ApplyState::Sending && form.check() {
                on_send.run(untrack(waits));
            }
        }) />
    }
}

/// The form's page: the whole screen on a phone, the pane beside the list on PC.
#[component]
pub fn ApplyPage(
    form: ApplyForm,
    #[prop(into)] name: Signal<String>,
    phone: bool,
    #[prop(into)] offline: Signal<bool>,
    on_send: Callback<bool>,
    on_retry: Callback<()>,
    /// Back to the workshop page; the answers stay.
    on_back: Callback<()>,
    /// "See my application" once it's sent (P1.05).
    on_see: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let sent = Memo::new(move |_| match form.state.get() {
        ApplyState::Sent => Some(false),
        ApplyState::Waiting => Some(true),
        _ => None,
    });
    let loaded = Memo::new(move |_| match form.state.get() {
        ApplyState::Loading => None,
        ApplyState::Error(code) => Some(Err(code)),
        _ => Some(Ok(())),
    });
    let title = Signal::derive(move || match sent.get() {
        Some(false) => t(ui.lang.get(), "ap-sent", None),
        Some(true) => t(ui.lang.get(), "ap-waiting", None),
        None => name.with(|n| named(ui.lang.get(), "af-title", n)),
    });
    let body = move || match (sent.get(), loaded.get()) {
        (Some(waiting), _) => {
            let key = if waiting {
                "ap-waiting-body"
            } else {
                "ap-sent-body"
            };
            view! { <p class="t-body ap-sent">{tr(key)}</p> }.into_any()
        }
        (_, None) => view! {
            <div class="ap-loading">{(0..4).map(|_| view! { <SkeletonRow /> }).collect_view()}</div>
        }
        .into_any(),
        (_, Some(Err(code))) => {
            let mut a = FluentArgs::new();
            a.set("code", code);
            view! {
                <StateBlock icon=Icon::Alert title=tr("ap-error")
                    body=t(ui.lang.get(), "server-error", Some(&a))
                    action=Box::new(move || view! {
                        <Button label=tr("me-retry") kind=ButtonKind::Secondary on_click=on_retry />
                    }.into_any()) />
            }
            .into_any()
        }
        (_, Some(Ok(()))) => view! {
            <Note form=form offline=offline />
            <p class="t-caption af-help">{tr("ap-profile")}</p>
            <Look form=form />
            <ApplyQuestions questions=form.questions answers=form.answers />
        }
        .into_any(),
    };
    let bar = move || match (sent.get(), loaded.get()) {
        (Some(_), _) => Some(view! { <Button label=tr("ap-see") on_click=on_see /> }.into_any()),
        (_, Some(Ok(()))) => Some(
            view! {
                {(!phone).then(|| view! {
                    <Button label=tr("give-cancel") kind=ButtonKind::Quiet on_click=on_back />
                })}
                <SendButton form=form offline=offline one_tap=false on_send=on_send />
            }
            .into_any(),
        ),
        _ => None,
    };
    view! {
        <div class="af ap" class:af-phone=phone>
            {phone.then(|| view! {
                <nav class="auth-nav give-nav">
                    <IconButton icon=Icon::Back label=tr("go-back") on_click=on_back />
                </nav>
            })}
            <h1 class="t-large-title af-title">{title}</h1>
            {body}
            {move || bar().map(|b| view! {
                <div class:pq-bar=phone class:af-bar=phone class:af-actions=!phone>{b}</div>
            })}
        </div>
    }
}

/// No questions: one tap (56:2183), over the workshop page.
#[component]
pub fn OneTapSheet(
    form: ApplyForm,
    #[prop(into)] page: Signal<Option<WorkshopPage>>,
    #[prop(into)] offline: Signal<bool>,
    on_send: Callback<bool>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let open = RwSignal::new(false);
    let want = Memo::new(move |_| form.open.get() && !form.as_page());
    Effect::new(move |_| {
        if open.get_untracked() != want.get() {
            open.set(want.get());
        }
    });
    Effect::new(move |_| {
        if !open.get() && want.get_untracked() {
            form.open.set(false);
        }
    });
    let title = Signal::derive(move || {
        let name = page.get().map(|p| p.name).unwrap_or_default();
        named(ui.lang.get(), "af-title", &name)
    });
    let body = Signal::derive(move || t(ui.lang.get(), "ap-one-tap", None));
    let facts = move || {
        let lang = ui.lang.get();
        let p = page.get()?;
        let row = |key: &str, value: Option<String>| {
            value.map(|v| {
                view! {
                    <div class="ap-fact">
                        <span class="t-body ap-fact-name">{t(lang, key, None)}</span>
                        <span class="t-body ap-fact-value">{v}</span>
                    </div>
                }
            })
        };
        let days = days_line(lang, &p);
        (days.is_some() || p.room.is_some()).then(|| {
            view! {
                <div class="ap-facts">
                    {row("ap-sessions", days)}
                    {row("ap-room", p.room.clone())}
                </div>
            }
        })
    };
    view! {
        <Sheet open=open title=title body=body form=true confirm_dialog=true
            actions=Box::new(move || view! {
                <SendButton form=form offline=offline one_tap=true on_send=on_send />
            }.into_any())>
            <Note form=form offline=offline />
            {facts}
        </Sheet>
    }
}

/// Sends a file to its one-time Drive link and answers the file's id there, saying how far it
/// is (0 to 100). Errors: F-500 stopped, F-502 refused.
pub async fn send_to_drive(
    url: &str,
    file: &web_sys::File,
    progress: impl Fn(u8) + 'static,
) -> Result<String, &'static str> {
    use wasm_bindgen::JsCast;
    use wasm_bindgen::closure::Closure;
    const STOPPED: &str = "F-500";
    let total = file.size();
    let xhr = web_sys::XmlHttpRequest::new().map_err(|_| STOPPED)?;
    xhr.open_with_async("PUT", url, true).map_err(|_| STOPPED)?;
    let mime = match file.type_() {
        m if m.is_empty() => "application/octet-stream".to_string(),
        m => m,
    };
    let _ = xhr.set_request_header("Content-Type", &mime);
    let on_progress =
        Closure::<dyn FnMut(web_sys::ProgressEvent)>::new(move |ev: web_sys::ProgressEvent| {
            progress((ev.loaded() / total.max(1.0) * 100.0).clamp(0.0, 100.0) as u8);
        });
    if let Ok(u) = xhr.upload() {
        u.set_onprogress(Some(on_progress.as_ref().unchecked_ref()));
    }
    let ended = js_sys::Promise::new(&mut |resolve, _| {
        xhr.set_onloadend(Some(&resolve));
    });
    xhr.send_with_opt_blob(Some(file)).map_err(|_| STOPPED)?;
    let _ = wasm_bindgen_futures::JsFuture::from(ended).await;
    drop(on_progress);
    let status = xhr.status().unwrap_or(0);
    if !(200..300).contains(&status) {
        return Err(if status == 403 { "F-502" } else { STOPPED });
    }
    xhr.response_text()
        .ok()
        .flatten()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .and_then(|v| v["id"].as_str().map(str::to_string))
        .ok_or(STOPPED)
}

/// Sends a picked file to the club's Drive, with its progress, and has the server record it.
pub fn upload_file(
    supa: wameedh_supa::Supa,
    session: wameedh_supa::auth::Session,
    up: crate::screens::apply_form::Upload,
) {
    leptos::task::spawn_local(async move {
        let done = up.done.clone();
        let progress = up.progress.clone();
        let fail = |code: &str| done(Err(code.into()));
        let (name, mime, total) = (up.file.name(), up.file.type_(), up.file.size());
        let url = match supa
            .application_file_link(&session, &up.question, &name, &mime, total as u64)
            .await
        {
            Ok(u) => u,
            Err(code) => return fail(code.as_str()),
        };
        let id = match send_to_drive(&url, &up.file, move |p| progress(p)).await {
            Ok(id) => id,
            Err(code) => return fail(code),
        };
        match supa.finish_application_file(&session, &id).await {
            Ok(file) => done(Ok(file)),
            Err(code) => fail(code.as_str()),
        }
    });
}

/// `#ap-*`: Figma's Embedded Systems form, answered.
#[cfg(debug_assertions)]
pub fn sample(form: &ApplyForm, state: &str) {
    use serde_json::json;
    let choice = |v: &str, en: &str| json!({ "value": v, "en": en });
    let questions: Vec<FormQuestion> = if state.starts_with("onetap") {
        Vec::new()
    } else {
        serde_json::from_value(json!([
            { "id": "why", "kind": "paragraph", "required": true, "label": { "en": "Why do you want to join?" } },
            { "id": "before", "kind": "choice", "required": true,
              "label": { "en": "Have you programmed a microcontroller before?" },
              "settings": { "choices": [choice("never", "Never"), choice("little", "A little"), choice("yes", "Yes")] } },
            { "id": "when", "kind": "checkboxes", "required": true,
              "label": { "en": "Which sessions can you attend? (all three for the certificate)" },
              "settings": { "choices": [choice("1", "Tue 8 Dec"), choice("2", "Thu 10 Dec"), choice("3", "Sun 13 Dec")] } },
            { "id": "cv", "kind": "file", "label": { "en": "Your CV or a project you made" },
              "settings": { "formats": ["pdf", "image"], "size_mb": 10, "files": 1 } }
        ]))
        .unwrap()
    };
    form.questions.set(questions);
    let a = form.answers;
    a.values.update(|v| {
        if state != "error" {
            v.insert(
                "why".into(),
                json!("I want to build a weather station for my L3 project and I have never used a microcontroller."),
            );
        }
        v.insert("before".into(), json!("never"));
        v.insert("when".into(), json!(["1", "2", "3"]));
        v.insert("cv".into(), json!(["f"]));
    });
    a.files.update(|f| {
        f.insert("f".into(), "line-follower-report.pdf, 2.4 MB".into());
    });
    form.state.set(match state {
        "loading" => ApplyState::Loading,
        "loaderror" => ApplyState::Error("D-503".into()),
        "sending" => ApplyState::Sending,
        "notsent" => ApplyState::NotSent("D-503".into()),
        "closed" => ApplyState::Closed("18:00".into()),
        "sent" => ApplyState::Sent,
        "waiting" => ApplyState::Waiting,
        _ => ApplyState::Asking,
    });
    if state == "error" {
        form.check();
    }
    if state == "uploading" {
        a.uploading.set(1);
    }
    form.open.set(true);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::screens::apply_form::is_empty;
    use serde_json::json;

    #[test]
    fn answers_that_say_nothing() {
        assert!(is_empty(None));
        assert!(is_empty(Some(&json!("  "))));
        assert!(is_empty(Some(&json!([]))));
        assert!(is_empty(Some(&json!([[], []]))));
        assert!(!is_empty(Some(&json!([[], ["1"]]))));
        assert!(!is_empty(Some(&json!("no"))));
    }

    #[test]
    fn the_days_of_the_sessions() {
        let p: WorkshopPage = serde_json::from_value(json!({
            "id": "w", "name": "PCB", "today": "2026-12-07", "status": "open",
            "sessions": [{ "day": "2026-12-10" }, { "day": "2026-12-13" }]
        }))
        .unwrap();
        let line = days_line(Lang::En, &p)
            .unwrap()
            .replace(['\u{2068}', '\u{2069}'], "");
        assert_eq!(line, "Thu 10 Dec and Sun 13 Dec");
    }
}
