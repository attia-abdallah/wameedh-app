//! P4.06 My certificates (section 108:2940, PC 114:7024): each one as it was given, its PDF,
//! and the link of the page that checks it. From Me.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::given::MyCertificate;
use wameedh_words::certificate::check_link;

use super::apply_form::Answers;
use super::certificate_paper::{CertificatePaper, Pictures};
use super::certificate_reveal::Flash;
use super::contacts::not_loaded;
use super::feedback_form::{FeedbackForm, FeedbackLook};
use super::shell::{Inspector, on_empty};
use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, IconButton, ListCard, ListRow, RowEnd, SkeletonCard, SkeletonRow,
    StateBlock,
};
use crate::i18n::t;
use crate::icons::Icon;
use crate::screens::applications::message;
use crate::shared::load::Load;

pub type MyCertificatesState = Load<Vec<MyCertificate>>;

/// "December 2026".
pub fn month(lang: Lang, month: &str) -> String {
    wameedh_core::date::Day::parse(&format!("{month}-01")).map_or_else(String::new, |d| {
        super::contacts::capital(&d.month_year(lang))
    })
}

/// Something is asked before its first look.
fn asks(c: &MyCertificate) -> bool {
    c.workshop.is_some() && c.questions.as_ref().is_some_and(|q| !q.is_empty())
}

/// What the page shows of what is under way.
#[derive(Clone, Copy)]
pub struct Look {
    pub picked: RwSignal<Option<String>>,
    pub saving: RwSignal<bool>,
    /// The code of a PDF that didn't download.
    pub failed: RwSignal<Option<String>>,
    pub copied: RwSignal<bool>,
    pub pictures: Pictures,
    /// The one being revealed (P4.05), and whether its light has gone by.
    pub reveal: RwSignal<Option<String>>,
    pub lit: RwSignal<bool>,
    /// The form before it.
    pub feedback: FeedbackLook,
}

impl Look {
    pub fn new(answers: Answers) -> Self {
        Self {
            picked: RwSignal::new(None),
            saving: RwSignal::new(false),
            failed: RwSignal::new(None),
            copied: RwSignal::new(false),
            pictures: RwSignal::new(Default::default()),
            reveal: RwSignal::new(None),
            lit: RwSignal::new(false),
            feedback: FeedbackLook::new(answers),
        }
    }

    pub fn pick(&self, id: Option<String>) {
        self.failed.set(None);
        self.copied.set(false);
        self.reveal.set(None);
        self.picked.set(id);
    }
}

#[derive(Clone, Copy)]
pub struct Acts {
    pub on_pdf: Callback<String>,
    pub on_picture: Callback<(String, String)>,
    /// Shown for the first time.
    pub on_opened: Callback<String>,
    /// What a workshop asked: its answers, or nothing when it is skipped.
    pub on_feedback: Callback<(String, bool)>,
    pub on_retry: Callback<()>,
    pub on_back: Callback<()>,
}

#[component]
pub fn MyCertificates(
    state: Signal<MyCertificatesState>,
    look: Look,
    acts: Acts,
    offline: Signal<bool>,
    phone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |key: &'static str| Signal::derive(move || t(ui.lang.get(), key, None));
    let all = Memo::new(move |_| {
        state.with(|s| match s {
            Load::Ready(l) => l.clone(),
            _ => Vec::new(),
        })
    });
    let open = Memo::new(move |_| {
        let id = look.picked.get();
        all.with(|l| {
            l.iter()
                .find(|c| Some(&c.id) == id.as_ref())
                // PC shows the first beside the list; so does a phone when it is the only one.
                .or_else(|| l.first().filter(|_| !phone || l.len() == 1))
                .cloned()
        })
    });
    // The organisers' questions come before its first look. Once open they stay, even when
    // the connection goes, with what was written.
    let asked = Memo::new(move |was: Option<&Option<MyCertificate>>| {
        let c = open.get().filter(|c| c.new && asks(c))?;
        let on = was.and_then(|w| w.as_ref()).is_some_and(|w| w.id == c.id);
        (on || !offline.get()).then_some(c)
    });
    Effect::new(move |was: Option<Option<String>>| {
        let now = asked.with(|c| c.as_ref().map(|c| c.id.clone()));
        let was = was.flatten();
        if now.is_some() && now != was {
            look.feedback.clear();
        }
        now.or(was)
    });
    // The first time one is opened it is revealed, whichever way it was opened. Offline it
    // waits: its picture couldn't show, nor the server know.
    Effect::new(move |_| {
        if offline.get() {
            return;
        }
        if let Some(c) = open.get().filter(|c| c.new && !asks(c))
            && look.reveal.with_untracked(|r| r.as_ref() != Some(&c.id))
        {
            look.lit.set(false);
            look.reveal.set(Some(c.id.clone()));
            acts.on_opened.run(c.id);
        }
    });
    let copy = move |code: String| {
        Callback::new(move |()| {
            let _ = window()
                .navigator()
                .clipboard()
                .write_text(&check_link(&code));
            look.copied.set(true);
        })
    };
    let share = move |code: String| {
        Callback::new(move |()| {
            let nav = window().navigator();
            if js_sys::Reflect::has(&nav, &"share".into()).unwrap_or(false) {
                let data = web_sys::ShareData::new();
                data.set_url(&check_link(&code));
                let _ = nav.share_with_data(&data);
            } else {
                copy(code.clone()).run(());
            }
        })
    };
    let notes = move |c: &MyCertificate| {
        let updated = c.updated.clone();
        move || {
            let lang = ui.lang.get();
            let updated = updated.as_ref().map(|d| {
                let mut a = FluentArgs::new();
                a.set("day", super::application_status::moment(lang, d));
                message("", Icon::Certificate, t(lang, "mc-updated", Some(&a)))
            });
            let failed = look.failed.get().map(|code| {
                let mut a = FluentArgs::new();
                a.set("code", code);
                message(
                    "form-message-error",
                    Icon::Alert,
                    t(lang, "cc-pdf-failed", Some(&a)),
                )
            });
            view! {
                {offline.get().then(|| message("", Icon::Offline, t(lang, "mc-offline", None)))}
                {updated}
                {failed}
                {look.copied.get().then(|| message("form-message-success", Icon::Check, t(lang, "mc-copied", None)))}
            }
        }
    };
    let buttons = move |c: &MyCertificate| {
        let id = c.id.clone();
        let code = c.code.clone();
        let pdf = view! {
            <Button label=tr("cc-pdf") busy=look.saving disabled=offline
                on_click=Callback::new(move |()| acts.on_pdf.run(id.clone())) />
        };
        let link =
            view! { <Button label=tr("mc-copy") kind=ButtonKind::Secondary on_click=copy(code) /> };
        if phone {
            view! { {link}{pdf} }.into_any()
        } else {
            view! { {pdf}{link} }.into_any()
        }
    };
    let paper = move |c: &MyCertificate| {
        view! {
            <div class="mc-paper">
                <CertificatePaper id=c.id.clone() code=c.code.clone() now=c.now.clone()
                    pictures=look.pictures on_picture=acts.on_picture />
            </div>
        }
    };
    let shows = move |c: &MyCertificate| {
        let what = if c.project {
            "mc-shows-project"
        } else {
            "mc-shows-what"
        };
        view! {
            <div class="mc-shows">
                <p class="t-label-regular">{tr("mc-shows")}</p>
                <p class="t-body">{tr(what)}</p>
            </div>
        }
    };
    let reveal = move |c: MyCertificate| {
        let id = c.id.clone();
        let link = share(c.code.clone());
        let about = {
            // A name in another alphabet keeps its own order inside the page's line.
            let about = format!("\u{2068}{}\u{2069}", c.now.about);
            let when = c.now.month.clone();
            move || {
                let lang = ui.lang.get();
                super::contacts::joined(lang, &[Some(&about), Some(&month(lang, &when))])
            }
        };
        let buttons = view! {
            <Button label=tr("mc-share-link") kind=ButtonKind::Secondary on_click=Callback::new(move |()| link.run(())) />
            <Button label=tr("cc-pdf") busy=look.saving disabled=offline on_click=Callback::new(move |()| acts.on_pdf.run(id.clone())) />
        };
        view! {
            <div class="ct mc reveal" class:ct-phone=phone class:pc-main=!phone>
                <div class="auth-nav give-nav ct-nav">
                    <IconButton icon=Icon::Back label=tr("go-back") on_click=Callback::new(move |_| look.reveal.set(None)) />
                </div>
                <div class="ct-page">
                    <p class="mc-month t-label-regular">{about}</p>
                    <h1 class="t-large-title">{tr("mc-yours")}</h1>
                    {notes(&c)}
                    {paper(&c)}
                    <div class=if phone { "ct-form-bar apl-bar" } else { "apl-actions" }>{buttons}</div>
                </div>
            </div>
        }
    };
    let revealed = Memo::new(move |_| {
        let id = look.reveal.get()?;
        all.with(|l| l.iter().find(|c| c.id == id).cloned())
    });
    let list = move || match state.get() {
        Load::Loading => view! {
            <ListCard>{(0..2).map(|_| view! { <SkeletonRow /> }).collect_view()}</ListCard>
        }
        .into_any(),
        Load::Error(code) => not_loaded(ui.lang.get(), "mc-error", code, acts.on_retry),
        Load::Ready(l) if l.is_empty() => view! {
            <StateBlock icon=Icon::Certificate title=tr("mc-none") body=tr("mc-none-body") />
        }
        .into_any(),
        Load::Ready(l) => {
            let lang = ui.lang.get();
            view! {
                <ListCard>
                    {l.into_iter().map(|c| {
                        let id = StoredValue::new(c.id.clone());
                        let on = Signal::derive(move || !phone && open.with(|o| o.as_ref().is_some_and(|o| id.with_value(|id| *id == o.id))));
                        view! {
                            <ListRow title=c.now.about.clone() caption=month(lang, &c.now.month) end=RowEnd::Chevron selected=on
                                on_click=Callback::new(move |()| look.pick(Some(id.get_value()))) />
                        }
                    }).collect_view()}
                </ListCard>
            }
            .into_any()
        }
    };

    let usual = move || {
        if phone {
            return view! {
                <div class="ct ct-phone mc">
                    {move || match open.get() {
                        Some(c) => {
                            let alone = all.with_untracked(|l| l.len() == 1);
                            let back = Callback::new(move |_| if alone { acts.on_back.run(()) } else { look.pick(None) });
                            view! {
                                <div class="auth-nav give-nav ct-nav">
                                    <IconButton icon=Icon::Back label=tr("go-back") on_click=back />
                                    <span class="ct-nav-end"><IconButton icon=Icon::Share label=tr("mc-share") on_click={ let share = share(c.code.clone()); Callback::new(move |_| share.run(())) } /></span>
                                </div>
                                <div class="ct-page">
                                    <p class="mc-month t-label-regular">{month(ui.lang.get(), &c.now.month)}</p>
                                    <h1 class="t-large-title" dir="auto">{c.now.about.clone()}</h1>
                                    {notes(&c)}
                                    {paper(&c)}
                                    {shows(&c)}
                                    <div class="ct-form-bar apl-bar">{buttons(&c)}</div>
                                </div>
                            }
                            .into_any()
                        }
                        None => view! {
                            <div class="auth-nav give-nav ct-nav">
                                <IconButton icon=Icon::Back label=tr("go-back") on_click=Callback::new(move |_| acts.on_back.run(())) />
                            </div>
                            <div class="ct-page">
                                <h1 class="t-large-title">{tr("me-certificates")}</h1>
                                {move || offline.get().then(|| message("", Icon::Offline, t(ui.lang.get(), "mc-offline", None)))}
                                {list}
                            </div>
                        }
                        .into_any(),
                    }}
                </div>
            }
            .into_any();
        }
        view! {
            <div class="ct mc pc-main" on:click=move |ev| if on_empty(&ev) { look.pick(None) }>
                <section class="list-pane ct-list mc-list">
                    <div class="apl-top">
                        <IconButton icon=Icon::Back label=tr("go-back") on_click=Callback::new(move |_| acts.on_back.run(())) />
                        <h1 class="t-large-title">{tr("me-certificates")}</h1>
                    </div>
                    {list}
                </section>
                {move || {
                    if matches!(state.get(), Load::Loading) {
                        return Some(view! { <Inspector><div class="ct-pane"><SkeletonCard /></div></Inspector> }.into_any());
                    }
                    let c = open.get()?;
                    Some(view! {
                        <Inspector>
                            <div class="ct-pane mc-pane">
                                <h2 class="t-title" dir="auto">{c.now.about.clone()}</h2>
                                {notes(&c)}
                                {paper(&c)}
                                <div class="apl-actions">{buttons(&c)}</div>
                                {shows(&c)}
                            </div>
                        </Inspector>
                    }.into_any())
                }}
            </div>
        }
        .into_any()
    };
    let ask = move |c: MyCertificate| {
        let workshop = StoredValue::new(c.workshop.unwrap_or_default());
        let say = move |skip: bool| {
            Callback::new(move |()| acts.on_feedback.run((workshop.get_value(), skip)))
        };
        view! {
            <FeedbackForm about=c.now.about questions=c.questions.unwrap_or_default() look=look.feedback
                on_send=say(false) on_skip=say(true) phone=phone />
        }
    };
    move || match revealed.get() {
        _ if asked.with(Option::is_some) => asked.get().map(ask).into_any(),
        Some(_) if !look.lit.get() => {
            view! { <Flash on_done=Callback::new(move |()| { let _ = look.lit.try_set(true); }) /> }
                .into_any()
        }
        Some(c) => reveal(c).into_any(),
        None => usual(),
    }
}

/// `#mc-*`: P4.06 with Figma's two (114:7024, 108:3009).
#[cfg(debug_assertions)]
#[component]
pub fn MyCertificatesPreview(state: String) -> impl IntoView {
    use wameedh_supa::given::Shown;
    provide_context(super::question_picture::debug_pictures());
    let look = Look::new(Answers::new(Callback::new(|_| ())));
    let one = |id: &str, code: &str, about: &str, month: &str| MyCertificate {
        id: id.into(),
        code: code.into(),
        workshop: Some(id.into()),
        now: Shown {
            name: "Amina Belkacem".into(),
            about: about.into(),
            month: month.into(),
            role: "attendee".into(),
            president: Some("Yacine Ouali".into()),
            ..Shown::default()
        },
        on: "2026-12-14".into(),
        updated: None,
        new: false,
        project: false,
        questions: None,
    };
    let mut all = vec![
        one("c1", "W-2026-0142", "Embedded Systems", "2026-12"),
        one("c2", "W-2026-0088", "Arduino first steps", "2026-11"),
    ];
    match state.as_str() {
        "updated" => all[0].updated = Some("2026-12-15".into()),
        "downloading" => look.saving.set(true),
        "notdownloaded" => look.failed.set(Some("F-500".into())),
        "copied" => look.copied.set(true),
        "none" => all.clear(),
        "flash" | "reveal" | "revealcopied" | "revealoffline" => {
            look.reveal.set(Some("c1".into()));
            look.lit.set(state != "flash");
            look.copied.set(state == "revealcopied");
        }
        _ => {}
    }
    if let Some(how) = state.strip_prefix("ask") {
        use serde_json::json;
        let mut l = json!([
            { "id": "how", "kind": "scale", "required": how == "missing",
              "label": { "en": "How was it?", "fr": "C’était comment ?", "ar": "كيف كانت؟" }, "settings": { "from": 1, "to": 5 } },
            { "id": "change", "kind": "paragraph",
              "label": { "en": "What should we change?", "fr": "Que faut-il changer ?", "ar": "ماذا نغيّر؟" } }
        ]);
        if how == "picture"
            && let Some(l) = l.as_array_mut()
        {
            l.insert(1, json!({ "id": "boards", "kind": "picture", "settings": { "picture": "boards",
                "caption": { "en": "The lab boards", "fr": "Les cartes du labo", "ar": "لوحات المختبر" } } }));
        }
        all[0].new = true;
        all[0].questions = serde_json::from_value(l).ok();
        // Opening the form empties it, so the sample is written after.
        let how = how.to_string();
        set_timeout(
            move || {
                let f = look.feedback;
                match how.as_str() {
                    "none" => {}
                    "missing" => f.answers.missing.set(vec!["how".into()]),
                    _ => f.answers.values.update(|v| {
                        v.insert("how".into(), json!("4"));
                        v.insert("change".into(), json!("More time on the lab boards, less on slides. The STM32 session was the best."));
                    }),
                }
                // The fields read the answers when they are drawn.
                f.answers.round.update(|r| *r += 1);
                f.sending.set(how == "sending");
                f.unsent.set((how == "unsent").then(|| "D-500".into()));
            },
            std::time::Duration::from_millis(30),
        );
    }
    if !matches!(state.as_str(), "list" | "none") {
        look.picked.set(Some("c1".into()));
    }
    let now = Signal::stored(match state.as_str() {
        "loading" => Load::Loading,
        "error" => Load::Error("D-503".into()),
        _ => Load::Ready(all),
    });
    let nothing = Callback::new(|_: ()| ());
    let acts = Acts {
        on_pdf: Callback::new(|_| ()),
        on_picture: Callback::new(|_| ()),
        on_opened: Callback::new(|_| ()),
        on_feedback: Callback::new(|_| ()),
        on_retry: nothing,
        on_back: nothing,
    };
    let offline = Signal::stored(state.ends_with("offline"));
    super::door::sample::framed("me", move |phone| {
        view! { <MyCertificates state=now look=look acts=acts offline=offline phone=phone /> }
            .into_any()
    })
}
