//! P1.12 Workshop editor (PC 57:3436, phone 57:3634): the workshop's name, "Draft. 6 of 9
//! parts filled. Seen by: …", then its 9 parts, each with a check when filled or a cross
//! when missing and what it holds. On PC the chosen part opens beside the list (Basics
//! first); on a phone it opens as its own page. States: full, loading, error, all parts
//! filled (140:10562 to 140:11550).
//!
//! P1.13 Basics (PC 453:4939, phone 58:3594): name, one-line summary (90 characters,
//! "Shown in lists"), description. Save; saving, saved, not saved (453:5963 to 453:6481),
//! and a summary too long (the error under the field).
//!
//! P1.14 Audience (PC 453:198, phone 57:3724): the P0.43 audience editor in the pane, with
//! the count in a box under it and Save; nobody matches, saving, not saved (453:1535 to
//! 453:2099). Figma's older stacked form was redrawn as the P0.43 editor first (16 Dec).
//!
//! The application form (P1.19) opens as its own page, on PC too: Figma draws it with its
//! own panel beside. Instructors open the workshop's team (P2.13), a page of its own. Preview
//! and Publish come with P1.23; a missing part names its preparation ticket once tickets
//! exist (P1.22).

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::date::Day;
use wameedh_core::{ErrorCode, Lang};
use wameedh_supa::audience::{AudienceCount, AudienceRule, Subjects};
use wameedh_supa::people::Catalogue;
use wameedh_supa::workshops::{Editor, PARTS};

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, IconButton, ListCard, ListRow, RowEnd, SkeletonRow, TextArea, TextField,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::shared::load::{Load, load_error};

/// The longest one-line summary (the database's check).
pub const SUMMARY_MAX: usize = 90;

pub type WeState = Load<Box<Editor>>;

/// Saving Basics.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BasicsState {
    Idle,
    Saving,
    Saved,
    NoName,
    Taken,
    Failed(ErrorCode),
}

/// What Audience edits (P1.14): the rule, what conditions can be about, today's count.
#[derive(Clone, Copy)]
pub struct AudienceForm {
    pub rule: RwSignal<AudienceRule>,
    pub subjects: RwSignal<Subjects>,
    pub count: RwSignal<Option<AudienceCount>>,
    pub saving: RwSignal<bool>,
    pub failed: RwSignal<Option<String>>,
}

impl AudienceForm {
    pub fn new() -> Self {
        Self {
            rule: RwSignal::new(AudienceRule::default()),
            subjects: RwSignal::new(Subjects::default()),
            count: RwSignal::new(None),
            saving: RwSignal::new(false),
            failed: RwSignal::new(None),
        }
    }

    /// From the draft: its rule, or the default (accounts see it, members apply).
    pub fn fill(&self, e: &Editor) {
        self.rule.set(e.audience.clone().unwrap_or_default());
        self.failed.set(None);
    }
}

impl Default for AudienceForm {
    fn default() -> Self {
        Self::new()
    }
}

/// What Basics edits, filled from the draft when it opens.
#[derive(Clone, Copy)]
pub struct BasicsForm {
    pub name: RwSignal<String>,
    pub summary: RwSignal<String>,
    pub description: RwSignal<String>,
    pub state: RwSignal<BasicsState>,
    /// What the draft holds, to know whether anything changed.
    pub saved: RwSignal<(String, String, String)>,
}

impl BasicsForm {
    pub fn new() -> Self {
        Self {
            name: RwSignal::new(String::new()),
            summary: RwSignal::new(String::new()),
            description: RwSignal::new(String::new()),
            state: RwSignal::new(BasicsState::Idle),
            saved: RwSignal::new(Default::default()),
        }
    }
    pub fn fill(&self, e: &Editor) {
        let now = (
            e.name.clone(),
            e.summary.clone().unwrap_or_default(),
            e.description.clone().unwrap_or_default(),
        );
        self.name.set(now.0.clone());
        self.summary.set(now.1.clone());
        self.description.set(now.2.clone());
        self.saved.set(now);
        self.state.set(BasicsState::Idle);
    }
    pub fn changed(&self) -> bool {
        let saved = self.saved.get();
        self.name.get() != saved.0
            || self.summary.get() != saved.1
            || self.description.get() != saved.2
    }
    pub fn summary_len(&self) -> usize {
        self.summary.with(|s| s.trim().chars().count())
    }
}

impl Default for BasicsForm {
    fn default() -> Self {
        Self::new()
    }
}

/// "IGEE students can see; L1 and up can apply" in Figma; until conditions read as words,
/// who can see and who can apply by kind.
fn audience_line(lang: Lang, rule: &AudienceRule) -> String {
    let see = match rule.see.mode.as_str() {
        "anyone" | "accounts" | "members" => rule.see.mode.as_str(),
        _ => "conditions",
    };
    if rule.apply.mode == "same" {
        return t(lang, &format!("we-aud-same-{see}"), None);
    }
    let apply = match rule.apply.mode.as_str() {
        "members" => "members",
        _ => "conditions",
    };
    let mut a = FluentArgs::new();
    a.set("see", t(lang, &format!("we-aud-see-{see}"), None));
    a.set("apply", t(lang, &format!("we-aud-apply-{apply}"), None));
    t(lang, "we-aud-two", Some(&a))
}

/// "24 seats, closes Mon 7 Dec at 23:59".
fn seats_line(lang: Lang, e: &Editor) -> String {
    let mut a = FluentArgs::new();
    a.set("n", e.seats.unwrap_or(0));
    let seats = t(lang, "we-seats", Some(&a));
    let Some((k, a)) = closing(lang, e) else {
        return seats;
    };
    let closes = t(lang, &format!("we-closes-{k}"), Some(&a));
    let mut a = FluentArgs::new();
    a.set("seats", seats);
    a.set("closes", closes);
    t(lang, "we-seats-line", Some(&a))
}

/// How applications close, as the end of a key (`date`, `before`, `seats`, `hand`, `last`)
/// and its words: P1.12's seats line and P1.23's published page say it their own way.
pub fn closing(lang: Lang, e: &Editor) -> Option<(&'static str, FluentArgs<'static>)> {
    let mut a = FluentArgs::new();
    let k = match e.closes.as_deref()? {
        "date" => {
            let at = e.closes_at.clone().unwrap_or_default();
            let (day, time) = at.split_once('T').unwrap_or((at.as_str(), ""));
            a.set(
                "day",
                Day::parse(day)
                    .map(|d| d.short_with_weekday(lang))
                    .unwrap_or_else(|| day.to_string()),
            );
            a.set("time", time.to_string());
            "date"
        }
        "before_first" => {
            a.set("h", e.closes_hours.unwrap_or(0));
            "before"
        }
        "seats" => "seats",
        "by_hand" => "hand",
        "last" => "last",
        _ => return None,
    };
    Some((k, a))
}

/// What a part's row says under its name.
pub fn part_caption(lang: Lang, e: &Editor, part: &str) -> String {
    if !e.is_filled(part) {
        return t(lang, "we-missing", None);
    }
    match part {
        "basics" => t(lang, "we-basics-line", None),
        "audience" => e
            .audience
            .as_ref()
            .map(|r| audience_line(lang, r))
            .unwrap_or_default(),
        "sessions" => {
            let mut a = FluentArgs::new();
            a.set("n", e.sessions.len());
            let sep = if lang == Lang::Ar { "، " } else { ", " };
            let mut parts = vec![t(lang, "we-sessions", Some(&a))];
            if !e.groups.is_empty() {
                let mut g = FluentArgs::new();
                g.set("n", e.groups.len());
                parts.push(t(lang, "we-groups", Some(&g)));
            }
            parts.extend(e.default_room.clone());
            parts.join(sep)
        }
        "seats" => seats_line(lang, e),
        "form" if e.no_questions => t(lang, "fb-none", None),
        "form" => {
            let mut a = FluentArgs::new();
            a.set("n", e.questions.len());
            t(lang, "we-questions", Some(&a))
        }
        "feedback" => crate::screens::feedback_setup::line(lang, &e.feedback),
        _ => t(lang, "we-filled", None),
    }
}

/// "Draft. 6 of 9 parts filled. Seen by: workshops power, media team".
pub fn editor_line(lang: Lang, e: &Editor) -> String {
    let mut a = FluentArgs::new();
    a.set("filled", e.filled_count());
    let all = e.filled_count() == PARTS.len();
    let key = match (e.published, all) {
        (true, true) => "we-line-published-all",
        (true, false) => "we-line-published",
        (false, true) => "we-line-all",
        (false, false) => "we-line",
    };
    t(lang, key, Some(&a))
}

/// The parts that open today.
/// The part a ticket opens on, when it has an editor.
pub fn opening(part: &str) -> Option<&'static str> {
    PARTS.iter().copied().find(|p| *p == part && opens(p))
}

fn opens(part: &str) -> bool {
    matches!(
        part,
        "basics"
            | "artwork"
            | "audience"
            | "sessions"
            | "seats"
            | "form"
            | "feedback"
            | "instructors"
            | "content"
    )
}

#[component]
pub fn WorkshopEditor(
    #[prop(into)] state: Signal<WeState>,
    /// The name from the list, shown while the draft loads.
    #[prop(into)]
    name: Signal<String>,
    phone: bool,
    /// The part open beside the list (PC) or as its page (phone).
    part: RwSignal<Option<&'static str>>,
    basics: BasicsForm,
    on_save_basics: Callback<()>,
    audience: AudienceForm,
    on_save_audience: Callback<()>,
    sessions: crate::screens::sessions::SessionsForm,
    on_save_sessions: Callback<()>,
    on_save_session: Callback<()>,
    on_delete_session: Callback<()>,
    /// P1.17: save or delete the group open in the editor.
    on_save_group: Callback<()>,
    on_delete_group: Callback<()>,
    /// P1.13 Artwork: its picture; each callback gets the workshop's id.
    artwork: crate::screens::artwork::ArtworkForm,
    on_send_picture: Callback<String>,
    on_remove_picture: Callback<String>,
    on_undo_picture: Callback<String>,
    /// P1.18.
    seats: crate::screens::seats::SeatsForm,
    on_save_seats: Callback<()>,
    /// P1.19.
    form: crate::screens::form_builder::FormBuilder,
    on_save_form: Callback<()>,
    /// P4.11: whom it asks, and its questions in the same builder.
    feedback: crate::screens::feedback_setup::SetupForm,
    feedback_form: crate::screens::form_builder::FormBuilder,
    feedback_acts: crate::screens::feedback_setup::SetupActs,
    /// P1.23: publishes the draft as it is.
    publish: crate::screens::publish::PublishForm,
    on_publish: Callback<()>,
    /// Missing parts sent as tickets.
    tickets: crate::screens::part_tickets::TicketsForm,
    on_send_tickets: Callback<crate::screens::part_tickets::Tickets>,
    /// What its more menu does.
    actions: crate::screens::workshop_options::OptionActions,
    /// What was just archived, brought back, shown in Past or hidden.
    #[prop(into)]
    changed: Signal<Option<crate::screens::workshop_options::Changed>>,
    /// `#we-more`: the menu open.
    #[prop(optional)]
    menu_shown: bool,
    #[prop(optional)] delete_shown: bool,
    /// No connection: Basics keeps the changes and saves them when it's back (140:11800).
    #[prop(optional, into)]
    offline: Signal<bool>,
    #[prop(into)] catalogue: Signal<Catalogue>,
    on_retry: Callback<()>,
    on_back: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let title = move || match state.get() {
        WeState::Ready(e) => e.name,
        _ => name.get(),
    };
    let line = move || match state.get() {
        WeState::Ready(e) => Some(editor_line(ui.lang.get(), &e)),
        _ => None,
    };
    let list = move || {
        let lang = ui.lang.get();
        match state.get() {
            WeState::Loading => view! {
                <div class="list-card we-loading">{(0..9).map(|_| view! { <SkeletonRow /> }).collect_view()}</div>
            }
            .into_any(),
            WeState::Error(code) => load_error(lang, "we-error", code, on_retry),
            WeState::Ready(e) => {
                let rows = PARTS
                    .iter()
                    .map(|&p| {
                        let missing = !e.is_filled(p);
                        let plain = part_caption(lang, &e, p);
                        let caption = Signal::derive(move || {
                            tickets
                                .part(p)
                                .filter(|_| missing)
                                .and_then(|x| crate::screens::part_tickets::sent_line(lang, &x))
                                .unwrap_or_else(|| plain.clone())
                        });
                        let lead = if e.is_filled(p) { Icon::Check } else { Icon::Close };
                        let open = opens(p);
                        view! {
                            <div class="we-part">
                            <ListRow title=t(lang, &format!("we-part-{p}"), None) caption=caption lead=lead strong=true
                                selected=Signal::derive(move || !phone && part.get() == Some(p))
                                end=if open { RowEnd::Chevron } else { RowEnd::Nothing }
                                on_click=Callback::new(move |_| if open { part.set(Some(p)) }) />
                            {missing.then(|| view! { <crate::screens::part_tickets::PartAction form=tickets part=p /> })}
                            </div>
                        }
                    })
                    .collect_view();
                view! {
                    <ListCard>{rows}</ListCard>
                    <crate::screens::part_tickets::SendAll form=tickets />
                }
                .into_any()
            }
        }
    };
    let pane = move || {
        if let WeState::Loading = state.get() {
            return view! {
                <div class="we-pane-loading">{(0..5).map(|_| view! { <SkeletonRow /> }).collect_view()}</div>
            }
            .into_any();
        }
        let WeState::Ready(e) = state.get() else {
            return ().into_any();
        };
        match part.get() {
            Some("basics") | None => view! {
                <Basics form=basics phone=phone can_edit=e.may_edit("basics") offline=offline on_save=on_save_basics
                    on_back=Callback::new(move |_| part.set(None)) />
            }
            .into_any(),
            // The picture is the media team's: the workshops power alone doesn't change it.
            Some("artwork") => view! {
                <crate::screens::artwork::Artwork form=artwork workshop=e.id.clone() picture=e.picture.clone()
                    phone=phone can_edit=e.edits.iter().any(|p| p == "artwork") offline=offline
                    on_send=on_send_picture on_remove=on_remove_picture on_undo=on_undo_picture
                    on_back=Callback::new(move |_| part.set(None)) />
            }
            .into_any(),
            // The content is written in the sessions themselves.
            Some("sessions" | "content") => view! {
                <crate::screens::sessions::Sessions form=sessions phone=phone can_edit=e.may_edit("sessions")
                    can_content=e.may_edit("content") || e.may_edit("sessions")
                    on_save=on_save_sessions on_save_session=on_save_session on_delete=on_delete_session
                    on_save_group=on_save_group on_delete_group=on_delete_group
                    on_back=Callback::new(move |_| part.set(None)) />
            }
            .into_any(),
            Some("seats") => view! {
                <crate::screens::seats::Seats form=seats phone=phone can_edit=e.may_edit("seats") on_save=on_save_seats
                    on_back=Callback::new(move |_| part.set(None)) />
            }
            .into_any(),
            Some("feedback") => view! {
                <crate::screens::feedback_setup::FeedbackSetup form=feedback questions=feedback_form acts=feedback_acts
                    phone=phone can_edit=e.feedback.may_edit offline=offline
                    on_back=Callback::new(move |_| part.set(None)) />
            }
            .into_any(),
            Some("audience") => {
                use crate::screens::audience::{AudienceEditor, AudiencePane};
                let pane = AudiencePane {
                    on_save: on_save_audience,
                    saving: audience.saving.into(),
                    can_edit: e.may_edit("audience"),
                    only_see: None,
                };
                let back = phone.then(|| Callback::new(move |_| part.set(None)));
                match back {
                    Some(b) => view! {
                        <AudienceEditor name=e.name.clone() rule=audience.rule subjects=audience.subjects
                            catalogue=catalogue count=audience.count failed=audience.failed phone=phone
                            on_back=b pane=pane />
                    }
                    .into_any(),
                    None => view! {
                        <AudienceEditor name=e.name.clone() rule=audience.rule subjects=audience.subjects
                            catalogue=catalogue count=audience.count failed=audience.failed phone=phone
                            pane=pane />
                    }
                    .into_any(),
                }
            }
            _ => ().into_any(),
        }
    };
    // P1.23: Preview and Publish under the list (57:3436); on a phone Preview sits in the
    // top bar and Publish fills the bottom one (57:3634). Gone once published.
    let ready = move || match state.get() {
        WeState::Ready(e) if e.can_edit && !e.published => Some(e),
        _ => None,
    };
    let publish_now = Callback::new(move |_| {
        let Some(e) = ready() else { return };
        if crate::screens::publish::missing(&e).is_empty() {
            on_publish.run(());
        } else {
            publish.open.set(true);
        }
    });
    let preview = Callback::new(move |_| {
        form.chosen.set(None);
        form.previewing.set(true);
    });
    let bar_error = move || match publish.state.get() {
        crate::screens::publish::PublishState::Failed(code) if !publish.open.get() => {
            let mut a = FluentArgs::new();
            a.set("code", code.as_str());
            Some(view! {
                <p class="form-message form-message-error t-label-regular" role="alert">
                    <IconView icon=Icon::Alert size=18 />
                    <span>{t(ui.lang.get(), "wp-failed", Some(&a))}</span>
                </p>
            })
        }
        _ => None,
    };
    let busy = Signal::derive(move || {
        !publish.open.get()
            && publish.state.get() == crate::screens::publish::PublishState::Publishing
    });
    // The more menu (830:696, 831:877; over, 935:99873): the same one as its row in Workshop
    // management. `#we-posteddelete` shows the question.
    let options = move || match state.get() {
        WeState::Ready(e) if e.can_edit => {
            Some(crate::screens::workshop_options::Optioned::editor(&e))
        }
        _ => None,
    };
    let asking = RwSignal::new(untrack(options).filter(|_| delete_shown));
    let more = move || {
        ui.lang.track();
        options().map(|of| {
            view! {
                <crate::screens::workshop_options::WorkshopOptions of=of phone=phone actions=actions
                    asking=asking shown=menu_shown />
            }
        })
    };
    let bar = move || {
        ready().map(|_| {
            view! {
                <div class="we-bar" class:we-bar-phone=phone>
                    {bar_error}
                    <div class="we-bar-buttons">
                        {(!phone).then(|| view! {
                            <Button label=tr("we-preview") kind=ButtonKind::Secondary on_click=preview />
                        })}
                        <Button label=tr("we-publish") kind=ButtonKind::Primary busy=busy on_click=publish_now />
                    </div>
                </div>
            }
        })
    };
    let missing = Signal::derive(move || match state.get() {
        WeState::Ready(e) => crate::screens::publish::missing(&e),
        _ => Vec::new(),
    });
    let head = move || {
        view! {
            {move || changed.get().map(|d| {
                crate::screens::workshop_options::changed_note(ui.lang.get(), d, actions.on_change)
            })}
            <h1 class="t-large-title we-title">{title}</h1>
            {move || line().map(|l| view! { <p class="t-label-regular we-line">{l}</p> })}
        }
    };
    // P1.19 takes the whole page, and so do the feedback questions (642:983).
    let asking_feedback = Memo::new(move |_| {
        part.get() == Some("feedback") && feedback.building.get() && !form.previewing.get()
    });
    let form_page = move || {
        let WeState::Ready(e) = state.get() else {
            return ().into_any();
        };
        let (form, on_save_form, may, back) = if asking_feedback.get() {
            (
                feedback_form,
                feedback_acts.on_save_questions,
                e.feedback.may_edit,
                Callback::new(move |_| feedback.building.set(false)),
            )
        } else {
            (
                form,
                on_save_form,
                e.may_edit("form"),
                Callback::new(move |_| part.set(None)),
            )
        };
        // P1.21 and P1.20 open over the list, and go back to it.
        if form.previewing.get() {
            return view! {
                <crate::screens::apply_form::FormPreview form=form workshop=e.name.clone() phone=phone />
            }
            .into_any();
        }
        if let Some(at) = form.editing.get() {
            return view! {
                <crate::screens::form_question::FormQuestionEditor form=form at=at phone=phone
                    on_save=on_save_form on_back=Callback::new(move |_| form.editing.set(None)) />
            }
            .into_any();
        }
        view! {
            <crate::screens::form_builder::FormBuilderPage form=form workshop=e.name.clone() phone=phone
                can_edit=may on_save=on_save_form on_back=back />
        }
        .into_any()
    };
    let page = move || {
        if phone {
            view! {
                <Show when=move || part.get().is_none()
                    fallback=move || view! { <div class="we we-phone we-phone-part">{pane}</div> }>
                    <div class="we we-phone">
                        <nav class="auth-nav give-nav we-nav">
                            <IconButton icon=Icon::Back label=tr("go-back") on_click=on_back />
                            <span class="we-nav-end">
                                {move || ready().map(|_| view! {
                                    <Button label=tr("we-preview") kind=ButtonKind::Quiet on_click=preview />
                                })}
                                {more}
                            </span>
                        </nav>
                        {head}
                        {list}
                        {bar}
                    </div>
                </Show>
            }
            .into_any()
        } else {
            view! {
                <div class="we">
                    <div class="we-list">
                        <nav class="auth-nav give-nav we-nav">
                            <IconButton icon=Icon::Back label=tr("go-back") on_click=on_back />
                            {more}
                        </nav>
                        {head}
                        {list}
                        {bar}
                    </div>
                    <div class="we-pane">{pane}</div>
                </div>
            }
            .into_any()
        }
    };
    let published = move || match (publish.state.get(), state.get()) {
        (crate::screens::publish::PublishState::Published(p), WeState::Ready(e)) => Some((p, e)),
        _ => None,
    };
    view! {
        <Show when=move || published().is_none()
            fallback=move || published().map(|(p, e)| view! {
                <crate::screens::publish::PublishedPage editor=*e published=p phone=phone
                    on_back=Callback::new(move |_| publish.state.set(crate::screens::publish::PublishState::Ready)) />
            })>
            <Show when=move || part.get() == Some("form") || form.previewing.get() || asking_feedback.get() fallback=page>
                {form_page}
            </Show>
        </Show>
        <crate::screens::publish::PublishDialog form=publish missing=missing on_publish=on_publish />
        <crate::screens::part_tickets::TicketsSheet form=tickets on_send=on_send_tickets />
        <crate::screens::workshop_options::DeleteQuestion asking=asking on_delete=actions.on_delete />
    }
}

/// P1.13 Basics.
#[component]
fn Basics(
    form: BasicsForm,
    phone: bool,
    can_edit: bool,
    offline: Signal<bool>,
    on_save: Callback<()>,
    on_back: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    // Typing clears a name error.
    Effect::new(move |was: Option<String>| {
        let now = form.name.get();
        if was.is_some_and(|w| w != now)
            && matches!(
                form.state.get_untracked(),
                BasicsState::NoName | BasicsState::Taken
            )
        {
            form.state.set(BasicsState::Idle);
        }
        now
    });
    let name_error = Signal::derive(move || match form.state.get() {
        BasicsState::NoName => Some(t(ui.lang.get(), "nw-no-name", None)),
        BasicsState::Taken => Some(t(ui.lang.get(), "wb-taken", None)),
        _ => None,
    });
    let summary_error = Signal::derive(move || {
        let n = form.summary_len();
        (n > SUMMARY_MAX).then(|| {
            let mut a = FluentArgs::new();
            a.set("n", n);
            a.set("max", SUMMARY_MAX);
            t(ui.lang.get(), "wb-summary-long", Some(&a))
        })
    });
    let summary_help = Signal::derive(move || {
        let mut a = FluentArgs::new();
        a.set("n", form.summary_len());
        a.set("max", SUMMARY_MAX);
        t(ui.lang.get(), "wb-summary-help", Some(&a))
    });
    let banner = move || {
        let lang = ui.lang.get();
        if offline.get() && can_edit {
            return Some(view! {
                <p class="form-message t-label-regular" role="status">
                    <IconView icon=Icon::Offline size=18 /><span>{t(lang, "wb-offline", None)}</span>
                </p>
            }
            .into_any());
        }
        match form.state.get() {
            BasicsState::Saved => Some(view! {
                <p class="form-message form-message-success t-label-regular" role="status">
                    <IconView icon=Icon::Check size=18 /><span>{t(lang, "wb-saved", None)}</span>
                </p>
            }
            .into_any()),
            BasicsState::Failed(code) => {
                let mut a = FluentArgs::new();
                a.set("code", code.as_str());
                Some(view! {
                    <p class="form-message form-message-error t-label-regular" role="alert">
                        <IconView icon=Icon::Alert size=18 /><span>{t(lang, "wb-failed", Some(&a))}</span>
                    </p>
                }
                .into_any())
            }
            _ => None,
        }
    };
    let save = Callback::new(move |_| {
        if offline.get_untracked()
            || form.state.get_untracked() == BasicsState::Saving
            || form.summary_len() > SUMMARY_MAX
        {
            return;
        }
        if form.name.with_untracked(|n| n.trim().is_empty()) {
            form.state.set(BasicsState::NoName);
            return;
        }
        on_save.run(());
    });
    let busy = Signal::derive(move || form.state.get() == BasicsState::Saving);
    // PC shows Save once something changed or a save answered (453:4939 has none,
    // 453:6221 has it); a phone keeps it in its bar.
    let shows_save =
        move || can_edit && (phone || form.changed() || form.state.get() != BasicsState::Idle);
    let disabled = Signal::stored(!can_edit);
    view! {
        <div class="wb" class:wb-phone=phone>
            {phone.then(|| view! {
                <nav class="auth-nav give-nav">
                    <IconButton icon=Icon::Back label=tr("go-back") on_click=on_back />
                </nav>
            })}
            <h2 class=if phone { "t-large-title wb-title" } else { "t-title wb-title" }>{tr("we-part-basics")}</h2>
            {banner}
            <form class="wb-form" on:submit=move |ev| { ev.prevent_default(); save.run(()) }>
                <TextField label=tr("nw-name") value=form.name error=name_error disabled=disabled autocomplete="off" />
                <TextArea label=tr("wb-summary") value=form.summary helper=summary_help error=summary_error
                    disabled=disabled />
                <TextArea label=tr("wb-description") value=form.description disabled=disabled />
            </form>
            {move || shows_save().then(|| view! {
                <div class:wb-save=!phone class:wb-bar=phone>
                    <Button label=tr("wb-save") busy=busy disabled=offline on_click=save />
                </div>
            })}
        </div>
    }
}

/// `#we-*` and `#wb-*`: Figma's Embedded Systems.
#[cfg(debug_assertions)]
#[component]
pub fn WorkshopEditorPreview(screen: &'static str, state: String) -> impl IntoView {
    use crate::screens::shell::{PcShell, Tool, use_pc};
    provide_context(crate::screens::artwork::debug_pictures());
    provide_context(crate::screens::question_picture::debug_pictures());
    let all = state == "allfilled";
    let pictured = screen == "wk"
        && matches!(
            state.as_str(),
            "full" | "changing" | "removed" | "notremoved" | "offline"
        );
    // `#wk-*` P1.13 Artwork.
    let artwork = crate::screens::artwork::ArtworkForm::new();
    if screen == "wk" {
        crate::screens::artwork::sample(&artwork, &state);
    }
    let mut editor: Editor = serde_json::from_value(serde_json::json!({
        "id": "w", "name": "Embedded Systems",
        "published": state.starts_with("posted") || state == "overmore", "done": state == "overmore", "applied": 24, "pictures": 146,
        "summary": "Program an STM32 from blinking an LED to reading sensors over I2C.",
        "description": "Three sessions in A103. Bring a laptop with STM32CubeIDE installed; boards are lent by logistics and returned at the end of each session.",
        "audience": { "see": { "mode": "accounts" }, "apply": { "mode": "members" } },
        "default_room": "A103", "seats": 24, "closes": "date", "closes_at": "2026-12-07T23:59",
        "can_edit": true,
        "sessions": [{ "id": "1" }, { "id": "2" }, { "id": "3" }],
        "picture": pictured.then_some("1"),
        "edits": if screen == "wk" && state == "readonly" { vec!["basics"] } else { vec!["artwork"] },
        "filled": { "basics": true, "artwork": all || pictured, "audience": true, "sessions": true, "seats": true,
            "form": all || screen == "wp", "instructors": all || screen == "wp" }
    }))
    .unwrap();
    // `#wfd-*` P4.11.
    let feedback = crate::screens::feedback_setup::SetupForm::new();
    let feedback_form = crate::screens::form_builder::FormBuilder::for_feedback();
    if screen == "wfd" {
        editor.feedback = crate::screens::feedback_setup::sample(&feedback, &feedback_form, &state);
        editor.filled.insert("form".into(), true);
        editor.filled.insert("instructors".into(), true);
    }
    let offline_state = state == "offline";
    let we = match state.as_str() {
        "loading" if screen != "wfd" => WeState::Loading,
        "error" if screen != "wfd" => WeState::Error("D-503".into()),
        _ => WeState::Ready(Box::new(editor.clone())),
    };
    let basics = BasicsForm::new();
    basics.fill(&editor);
    match state.as_str() {
        "saving" => basics.state.set(BasicsState::Saving),
        "saved" => basics.state.set(BasicsState::Saved),
        "notsaved" => basics.state.set(BasicsState::Failed(ErrorCode::D500)),
        "toolong" => basics.summary.set(
            "Program an STM32 microcontroller from blinking an LED all the way to reading several sensors over I2C and SPI."
                .into(),
        ),
        "noname" => {
            basics.name.set(String::new());
            basics.state.set(BasicsState::NoName);
        }
        _ => {}
    }
    // `#wa-*` P1.14 Audience: Figma's IGEE students or mentors see it, L2 and L3 apply.
    let audience = AudienceForm::new();
    if screen == "wa" {
        let (subjects, mut rule, count) = crate::screens::audience::sample(state == "nobody");
        // `#wa-and`: two conditions in one group, to check they line up.
        if state == "and"
            && let Some(g) = rule.see.groups.first_mut()
        {
            g.push(wameedh_supa::audience::Condition {
                on: "question".into(),
                key: "level".into(),
                op: "is".into(),
                value: serde_json::json!("L3"),
            });
        }
        audience.subjects.set(subjects);
        audience.rule.set(rule);
        audience.count.set(Some(count));
        audience.saving.set(state == "saving");
        audience
            .failed
            .set((state == "notsaved").then(|| "D-500".to_string()));
    }
    // `#ws-*`, `#wse-*`, `#wdt-*` P1.15 and P1.16.
    let sessions = crate::screens::sessions::SessionsForm::new();
    match screen {
        "ws" => crate::screens::sessions::sample(&sessions, &state),
        "wse" => crate::screens::sessions::sample_editor(&sessions, &state),
        "wdt" => crate::screens::sessions::sample_editor(
            &sessions,
            match state.as_str() {
                "endbefore" => "pickerwrong",
                "date" => "pickerdate",
                "months" => "pickermonths",
                "years" => "pickeryears",
                _ => "picker",
            },
        ),
        _ => {}
    }
    // `#wsc-*` P1.18.
    let seats = crate::screens::seats::SeatsForm::new();
    if screen == "wsc" {
        crate::screens::seats::sample(&seats, &state);
    }
    // `#wf-*` P1.19.
    let form = crate::screens::form_builder::FormBuilder::new();
    if screen == "wf" {
        crate::screens::form_builder::sample(&form, &state);
        if let Some(q) = state.strip_prefix('q') {
            let at = crate::screens::form_question::sample(&form, q);
            form.chosen.set(None);
            form.editing.set(Some(at));
        }
    }
    // `#wp-*` P1.23: Figma's artwork and session content missing.
    let publish = crate::screens::publish::PublishForm::new();
    if screen == "wp" {
        use crate::screens::publish::PublishState;
        publish.open.set(matches!(
            state.as_str(),
            "missing" | "publishing" | "failed"
        ));
        publish.state.set(match state.as_str() {
            "publishing" => PublishState::Publishing,
            "failed" => PublishState::Failed(ErrorCode::D500),
            "published" => PublishState::Published(wameedh_supa::workshops::Published {
                slug: "embedded-systems".into(),
                see: 161,
            }),
            _ => PublishState::Ready,
        });
    }
    let nothing = crate::screens::workshop_options::OptionActions {
        on_send: Callback::new(|_| ()),
        on_change: Callback::new(|_| ()),
        on_delete: Callback::new(|_| ()),
    };
    let menu_shown = matches!(state.as_str(), "more" | "postedmore" | "overmore");
    let delete_shown = state == "posteddelete";
    let tickets = crate::screens::part_tickets::TicketsForm::new();
    if screen == "we" && state.starts_with("ticket") {
        crate::screens::part_tickets::sample(&tickets, &state);
    }
    let we = StoredValue::new(we);
    let pc = use_pc();
    let page = move |phone: bool| {
        let first = match screen {
            "wa" => Some("audience"),
            "ws" | "wse" | "wdt" => Some("sessions"),
            "wb" => Some("basics"),
            "wk" => Some("artwork"),
            "wsc" => Some("seats"),
            "wf" => Some("form"),
            "wfd" => Some("feedback"),
            _ => (!phone).then_some("basics"),
        };
        let part = RwSignal::new(first);
        let is_offline = Signal::stored(offline_state);
        view! {
            <WorkshopEditor state=Signal::stored(we.get_value()) name="Embedded Systems" phone=phone
                part=part basics=basics on_save_basics=Callback::new(|_| ())
                audience=audience on_save_audience=Callback::new(|_| ()) catalogue=Catalogue::default()
                sessions=sessions on_save_sessions=Callback::new(|_| ()) on_save_session=Callback::new(|_| ())
                on_delete_session=Callback::new(|_| ()) on_save_group=Callback::new(|_| ())
                on_delete_group=Callback::new(|_| ()) artwork=artwork
                on_send_picture=Callback::new(|_| ()) on_remove_picture=Callback::new(|_| ())
                on_undo_picture=Callback::new(|_| ()) seats=seats on_save_seats=Callback::new(|_| ())
                form=form on_save_form=Callback::new(|_| ())
                feedback=feedback feedback_form=feedback_form feedback_acts=crate::screens::feedback_setup::SetupActs {
                    on_save: Callback::new(|_| ()), on_save_questions: Callback::new(|_| ()), on_people: Callback::new(|_| ()),
                } publish=publish on_publish=Callback::new(|_| ())
                tickets=tickets on_send_tickets=Callback::new(|_| ())
                actions=nothing changed=None menu_shown=menu_shown delete_shown=delete_shown offline=is_offline
                on_retry=Callback::new(|_| ()) on_back=Callback::new(|_| ()) />
        }
    };
    view! {
        <Show when=move || pc.get() fallback=move || page(true)>
            <PcShell expanded=RwSignal::new(true)
                tools=Signal::stored(vec![Tool::People, Tool::WorkshopManagement, Tool::CheckIn, Tool::Media, Tool::Logistics])
                selected=RwSignal::new("workshop-management")>
                {page(false)}
            </PcShell>
        </Show>
    }
}
