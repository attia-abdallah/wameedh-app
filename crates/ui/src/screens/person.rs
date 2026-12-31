//! P0.31 Person (admin view): one person's page, opened from People (Open).
//!
//! PC (73:13663): the photo, name and one line ("@amina.bk. L3, group 2. Member since
//! October 2025. W-0142"), the actions at the end, then tabs under a hairline: Person,
//! Titles, Powers, Points and stars, Attendance, Log. Phone (132:59783): Back, the name
//! and line, the tabs as a row of choices (Person, Titles, Powers, Log).
//!
//! The Person tab: Profile answers (the person's own, short labels as Figma has them),
//! Filled by admins (R58), Internal notes (R14), Contact with Public. Titles and Powers
//! read the same card as People's inspector. Actions show only when their screen is
//! built (nothing that goes nowhere).

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::people::{Card, Catalogue, PersonPage};
use wameedh_supa::profile::QuestionKind;

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, IconButton, ListCard, ListRow, RowEnd, SectionHeader, SkeletonRow,
    StateBlock,
};
use crate::i18n::{Sentences, t};
use crate::icons::{Icon, IconView};
use crate::screens::complete_profile::local_phone;
use crate::screens::people::{CardState, title_name};
use crate::shared::load::Load;

pub type PageState = Load<Box<PersonPage>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PersonTab {
    Person,
    Titles,
    Powers,
    Points,
    Attendance,
    Log,
}

impl PersonTab {
    fn key(self) -> &'static str {
        match self {
            Self::Person => "person-tab-person",
            Self::Titles => "person-tab-titles",
            Self::Powers => "person-tab-powers",
            Self::Points => "person-tab-points",
            Self::Attendance => "person-tab-attendance",
            Self::Log => "person-tab-log",
        }
    }
    /// PC shows all six; a phone has no Points and stars (132:59783).
    fn shown(phone: bool) -> &'static [PersonTab] {
        if phone {
            &[
                Self::Person,
                Self::Titles,
                Self::Powers,
                Self::Attendance,
                Self::Log,
            ]
        } else {
            &[
                Self::Person,
                Self::Titles,
                Self::Powers,
                Self::Points,
                Self::Attendance,
                Self::Log,
            ]
        }
    }
}

/// The header line: "@amina.bk. L3, group 2. Member since October 2025. W-0142".
pub fn page_line(lang: Lang, p: &PersonPage) -> String {
    let mut parts = Vec::new();
    if let Some(u) = &p.username {
        parts.push(format!("\u{2066}@{u}\u{2069}"));
    }
    let answer = |k: &str| {
        p.answers
            .iter()
            .find(|a| a.key == k)
            .and_then(|a| a.value.as_str().map(str::to_string))
    };
    match (answer("level"), answer("group")) {
        (Some(l), Some(g)) => {
            let mut a = FluentArgs::new();
            a.set("level", l);
            a.set("group", g);
            parts.push(t(lang, "people-level-group", Some(&a)));
        }
        (Some(l), None) => parts.push(l),
        _ => {}
    }
    let since = p
        .admin_value("joined")
        .and_then(|m| Day::parse(&format!("{m}-01")))
        .or_else(|| Day::parse(&p.account_since));
    if let Some(d) = since {
        let mut a = FluentArgs::new();
        a.set("since", d.month_year(lang));
        parts.push(t(lang, "people-member-since", Some(&a)));
    }
    if let Some(card) = p.admin_value("member_card") {
        parts.push(crate::screens::contacts::whole(&card));
    }
    parts.sentences()
}

/// A label Figma shortens for the built-in questions ("IGEE student"); any other
/// question keeps the label the app admin wrote.
fn answer_label(lang: Lang, key: &str, written: &str, gender: Option<&str>) -> String {
    let id = format!("person-q-{}", key.replace('_', "-"));
    let mut a = FluentArgs::new();
    a.set("gender", gender.unwrap_or("other").to_string());
    let s = t(lang, &id, Some(&a));
    if s == id { written.to_string() } else { s }
}

/// The file of an answer that is one.
pub fn answer_file(a: &wameedh_supa::people::PageAnswer) -> Option<wameedh_supa::tasks::TaskFile> {
    (a.kind == QuestionKind::File)
        .then(|| serde_json::from_value(a.value.clone()).ok())
        .flatten()
}

/// What an answer says, in the reader's words; nothing when there is nothing to say.
pub fn answer_said(lang: Lang, a: &wameedh_supa::people::PageAnswer) -> String {
    let pick = |v: &str| {
        a.options
            .iter()
            .find(|o| o.value == v)
            .map(|o| o.words.get(lang.tag()).to_string())
            .unwrap_or_else(|| v.to_string())
    };
    let text = a.value.as_str();
    match a.kind {
        QuestionKind::YesNo => a.value.as_bool().map_or_else(String::new, |yes| {
            t(lang, if yes { "profile-yes" } else { "profile-no" }, None)
        }),
        QuestionKind::Choice | QuestionKind::Dropdown => text.map(pick).unwrap_or_default(),
        QuestionKind::MultiChoice => {
            let words: Vec<String> = a
                .value
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|v| v.as_str())
                .map(pick)
                .collect();
            words.join(if lang == Lang::Ar { "، " } else { ", " })
        }
        QuestionKind::Date => text
            .and_then(Day::parse)
            .map(|d| d.format(lang))
            .unwrap_or_default(),
        QuestionKind::Photo => String::new(),
        QuestionKind::File => answer_file(a)
            .map(|f| crate::screens::contacts::whole(&f.name))
            .unwrap_or_default(),
        _ => match &a.value {
            serde_json::Value::String(s) => s.clone(),
            serde_json::Value::Number(n) => n.to_string(),
            _ => String::new(),
        },
    }
}

/// One line of the profile answers.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AnswerRow {
    pub label: String,
    pub value: String,
    /// The key of a locked answer, for its unlock (P0.42).
    pub locked: Option<String>,
    /// The id of the file it opens.
    pub file: Option<String>,
}

/// The profile answers as rows. Level and group share one row.
pub fn answer_rows(lang: Lang, p: &PersonPage) -> Vec<AnswerRow> {
    let tag = lang.tag();
    let gender = p.admin_value("gender");
    let plain = |label, value| AnswerRow {
        label,
        value,
        ..AnswerRow::default()
    };
    let mut rows = Vec::new();
    if let Some(u) = &p.username {
        rows.push(plain(t(lang, "person-q-username", None), u.clone()));
    }
    if let Some(ph) = &p.phone {
        rows.push(plain(t(lang, "person-q-phone", None), local_phone(ph)));
    }
    let group = p
        .answers
        .iter()
        .find(|a| a.key == "group")
        .and_then(|a| a.value.as_str().map(str::to_string));
    for a in &p.answers {
        if a.key == "group" && a.follows.as_deref() == Some("level") {
            continue;
        }
        let mut locked = (a.locks && !a.unlocked).then(|| a.key.clone());
        let value = match a.kind {
            // A long answer doesn't fit a row: a locked one offers its unlock (P0.42).
            QuestionKind::LongText if a.locks && !a.unlocked => {
                t(lang, "person-locked-unlock", None)
            }
            QuestionKind::File => {
                // Opened by its row; a locked one has a second row for its unlock.
                let name = answer_said(lang, a);
                if locked.is_some() && !name.is_empty() {
                    rows.push(AnswerRow {
                        label: answer_label(lang, &a.key, a.label.get(tag), gender.as_deref()),
                        value: t(lang, "person-locked-unlock", None),
                        locked: locked.take(),
                        file: None,
                    });
                }
                name
            }
            _ => answer_said(lang, a),
        };
        if value.is_empty() {
            continue;
        }
        if a.key == "level"
            && let Some(g) = &group
        {
            let mut args = FluentArgs::new();
            args.set("level", value);
            args.set("group", g.clone());
            rows.push(AnswerRow {
                locked,
                ..plain(
                    t(lang, "person-q-level-group", None),
                    t(lang, "people-level-group", Some(&args)),
                )
            });
            continue;
        }
        rows.push(AnswerRow {
            label: answer_label(lang, &a.key, a.label.get(tag), gender.as_deref()),
            value,
            locked,
            file: answer_file(a).map(|f| f.id),
        });
    }
    rows
}

/// What a field admins fill in says, in the reader's words; a switch's is "true" or "false".
pub fn field_value(lang: Lang, f: &wameedh_supa::people::AdminField) -> String {
    let tag = lang.tag();
    let raw = match &f.value {
        Some(serde_json::Value::String(s)) => s.clone(),
        Some(other) => other.to_string(),
        None => String::new(),
    };
    match f.kind.as_str() {
        "choice" => f
            .options
            .iter()
            .find(|o| o.value == raw)
            .map(|o| o.words.get(tag).to_string())
            .unwrap_or_default(),
        "file" => crate::screens::fill_field::file_of(f)
            .map(|f| f.name)
            .unwrap_or_default(),
        "month" => Day::parse(&format!("{raw}-01"))
            .map(|d| d.month_year(lang))
            .unwrap_or_default(),
        // Several choices: their names, in the field's order.
        "multi_choice" => {
            let picked: Vec<String> = serde_json::from_str(&raw).unwrap_or_default();
            f.options
                .iter()
                .filter(|o| picked.contains(&o.value))
                .map(|o| o.words.get(tag).to_string())
                .collect::<Vec<_>>()
                .join(", ")
        }
        _ => raw,
    }
}

/// Filled by admins: (key, label, value).
fn admin_rows(lang: Lang, p: &PersonPage) -> Vec<(String, String, String)> {
    p.admin
        .iter()
        .map(|f| {
            (
                f.key.clone(),
                f.label.get(lang.tag()).to_string(),
                field_value(lang, f),
            )
        })
        .collect()
}

fn contact_label(lang: Lang, kind: &str) -> String {
    t(lang, &format!("contact-{kind}"), None)
}

#[component]
pub fn Person(
    #[prop(into)] state: Signal<PageState>,
    #[prop(into)] card: Signal<Option<CardState>>,
    #[prop(into)] catalogue: Signal<Catalogue>,
    tab: RwSignal<PersonTab>,
    /// Their name and line as People already shows them, kept while the page loads or fails.
    #[prop(into)]
    known: Signal<(String, String)>,
    /// The person's photo, ready to show (an object URL), when they have one.
    #[prop(into)]
    photo: Signal<Option<String>>,
    phone: bool,
    on_back: Callback<()>,
    on_retry: Callback<()>,
    #[prop(optional)] on_star: Option<Callback<()>>,
    #[prop(optional)] on_notify: Option<Callback<()>>,
    /// Holds the Send notifications power (P0.46): Send a notification shows.
    #[prop(optional, into)]
    notifies: Option<Signal<bool>>,
    /// Close the account (P0.31b), the app admin's only.
    #[prop(optional)]
    on_close_account: Option<Callback<()>>,
    #[prop(optional, into)] closes: Signal<bool>,
    #[prop(optional)] on_suspend: Option<Callback<()>>,
    /// Suspend shows only to the president or the app admin, while not suspended (P0.36).
    #[prop(optional, into)]
    suspends: Signal<bool>,
    #[prop(optional)] on_give_title: Option<Callback<()>>,
    /// Give a title shows only to whoever may give titles (the titles power, edit).
    #[prop(optional, into)]
    gives_titles: Signal<bool>,
    #[prop(optional)] on_give_powers: Option<Callback<()>>,
    #[prop(optional)] on_add_field: Option<Callback<()>>,
    #[prop(optional)] on_add_note: Option<Callback<()>>,
    /// P0.31 fill a field (747:487): a click on a field admins fill in, by its key.
    #[prop(optional)]
    on_fill: Option<Callback<String>>,
    /// Opens the file somebody answered a question with, by its id.
    #[prop(optional)]
    on_answer_file: Option<Callback<String>>,
    /// Under the header: suspended or banned (P0.36), with the way to end it.
    #[prop(optional, into)]
    notice: Option<ViewFn>,
    /// Unlock one answer (P0.42): a locked answer's row opens it, with the answer's key.
    #[prop(optional)]
    on_unlock: Option<Callback<String>>,
    /// Whoever may unlock (the people power, edit).
    #[prop(optional, into)]
    unlocks: Signal<bool>,
    /// The Points and stars tab's body (P0.49).
    #[prop(optional, into)]
    points_tab: Option<ViewFn>,
    /// Holds the stars and badges power (edit): Give a star shows (P0.49).
    #[prop(optional, into)]
    gives_stars: Option<Signal<bool>>,
    /// A done line under the tabs: "Sent to Amina. It's in their Inbox" (242:113261).
    #[prop(optional, into)]
    done: Signal<Option<String>>,
    /// Holds the points or the stars and badges power: the tab shows.
    #[prop(optional, into)]
    shows_points: Option<Signal<bool>>,
    /// The Log tab's body (73:14156).
    #[prop(optional, into)]
    log_tab: Option<ViewFn>,
    /// Reads the audit log: the Log tab shows.
    #[prop(optional, into)]
    shows_log: Option<Signal<bool>>,
    /// The Attendance tab's body (P8.04); on a phone a page of its own (301:122707).
    #[prop(optional, into)]
    attendance_tab: Option<ViewFn>,
    /// Holds the people or the attendance power: the tab shows.
    #[prop(optional, into)]
    shows_attendance: Option<Signal<bool>>,
    /// "Doesn't want to appear in posts", owned by the caller: switching it on asks why
    /// (174:79936). Without it the switch only shows the saved value.
    #[prop(optional)]
    posts: Option<RwSignal<bool>>,
    /// May switch it (the people or pictures power, edit).
    #[prop(optional, into)]
    switches_posts: Option<Signal<bool>>,
    /// "It didn't save. Try again. Error D-500" above Filled by admins (174:80332).
    #[prop(optional, into)]
    admin_error: Signal<Option<String>>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let has_points = points_tab.is_some();
    let has_log = log_tab.is_some();
    let has_attendance = attendance_tab.is_some();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let page = Memo::new(move |_| match state.get() {
        PageState::Ready(p) => Some(*p),
        _ => None,
    });
    let alone = Memo::new(move |_| {
        phone && tab.get() == PersonTab::Attendance && page.with(Option::is_some)
    });

    let header = move || {
        let lang = ui.lang.get();
        let loading = matches!(state.get(), PageState::Loading);
        let (name, line) = page
            .get()
            .map(|p| (p.full_name.clone(), page_line(lang, &p)))
            .unwrap_or_else(|| known.get());
        let initial = view! {
            <div class="person-photo">
                {move || match photo.get() {
                    Some(src) => view! { <img src=src alt="" /> }.into_any(),
                    None => view! { <IconView icon=Icon::Me size=24 /> }.into_any(),
                }}
            </div>
        };
        let actions = (!phone).then(|| {
            view! {
                <div class="person-actions">
                    {on_star.map(|cb| view! { <Show when=move || gives_stars.is_none_or(|g| g.get())><Button label=tr("person-give-star") kind=ButtonKind::Quiet on_click=Callback::new(move |_| cb.run(())) /></Show> })}
                    {on_notify.map(|cb| view! { <Show when=move || notifies.is_none_or(|n| n.get())><Button label=tr("person-notify") kind=ButtonKind::Quiet on_click=Callback::new(move |_| cb.run(())) /></Show> })}
                    {on_close_account.map(|cb| view! { <Show when=move || closes.get()><Button label=tr("person-close-account") kind=ButtonKind::Quiet on_click=Callback::new(move |_| cb.run(())) /></Show> })}
                    {on_suspend.map(|cb| view! { <Show when=move || suspends.get()><Button label=tr("person-suspend") kind=ButtonKind::Secondary on_click=Callback::new(move |_| cb.run(())) /></Show> })}
                </div>
            }
        });
        view! {
            <header class="person-head">
                {(!phone).then_some(initial)}
                {if loading {
                    view! { <div class="person-name person-head-skeleton" aria-busy="true"><span></span><span></span></div> }.into_any()
                } else {
                    view! {
                        <div class="person-name">
                            <h1 class="t-large-title">{name}</h1>
                            <p class="person-line t-body">{line}</p>
                        </div>
                    }.into_any()
                }}
                {actions}
            </header>
        }
    };

    let tabs = move || {
        let lang = ui.lang.get();
        // Points and stars shows only when there's something to fill it (P0.49).
        let items = PersonTab::shown(phone)
            .iter()
            .filter(|&&k| {
                (k != PersonTab::Points || (has_points && shows_points.is_none_or(|s| s.get())))
                    && (k != PersonTab::Attendance
                        || (has_attendance && shows_attendance.is_none_or(|s| s.get())))
                    && (k != PersonTab::Log || (has_log && shows_log.is_none_or(|s| s.get())))
            })
            .map(|&k| {
                view! {
                    <button type="button" role="tab"
                        class=if phone { "person-tab t-label" } else { "person-tab t-body-strong" }
                        class:person-tab-on=move || tab.get() == k
                        aria-selected=move || if tab.get() == k { "true" } else { "false" }
                        on:click=move |_| tab.set(k)>
                        {t(lang, k.key(), None)}
                    </button>
                }
            })
            .collect_view();
        view! { <nav class="person-tabs" class:person-tabs-phone=phone role="tablist">{items}</nav> }
    };

    let person_tab = move |p: PersonPage| {
        let lang = ui.lang.get();
        let locked = t(lang, "person-locked-unlock", None);
        let answers = answer_rows(lang, &p)
            .into_iter()
            .map(|row| {
                let AnswerRow { label, value, locked: key, file } = row;
                let unlock = key.filter(|_| unlocks.get()).zip(on_unlock);
                let click = file
                    .zip(on_answer_file)
                    .or(unlock)
                    .map(|(what, cb)| Callback::new(move |_| cb.run(what.clone())));
                // Phone (132:59783): a locked long answer is a caption with a chevron.
                if phone && value == locked {
                    match click {
                        Some(c) => view! { <ListRow title=label caption=Signal::stored(value) end=RowEnd::Chevron on_click=c /> }.into_any(),
                        None => view! { <ListRow title=label caption=Signal::stored(value) end=RowEnd::Nothing /> }.into_any(),
                    }
                } else {
                    match click {
                        Some(c) => view! { <ListRow title=label end=RowEnd::Value(Signal::stored(value)) on_click=c /> }.into_any(),
                        None => view! { <ListRow title=label end=RowEnd::Value(Signal::stored(value)) /> }.into_any(),
                    }
                }
            })
            .collect_view();
        let this_year = js_sys::Date::new_0().get_full_year() as i32;
        let posts_line = p
            .admin
            .iter()
            .find(|f| f.key == "no_posts")
            .and_then(|f| crate::screens::person_log::posts_line(lang, f, this_year));
        let admin = admin_rows(lang, &p)
            .into_iter()
            .map(|(key, label, value)| {
                if key == "no_posts" {
                    let on = posts.unwrap_or_else(|| RwSignal::new(value == "true"));
                    let lock = switches_posts.map(|s| Signal::derive(move || !s.get()));
                    match lock {
                        Some(off) => view! {
                            <div class="row">
                                <span class="row-text"><span class="row-title t-body">{label.clone()}</span></span>
                                <crate::controls::Switch on=on label=Signal::stored(label) disabled=off />
                            </div>
                        }
                        .into_any(),
                        None => view! { <ListRow title=label end=RowEnd::Switch(on) /> }.into_any(),
                    }
                } else {
                    let fills = p
                        .admin
                        .iter()
                        .find(|f| f.key == key)
                        .is_some_and(crate::screens::fill_field::fillable);
                    match on_fill.filter(|_| fills) {
                        Some(cb) => view! {
                            <ListRow title=label end=RowEnd::Value(Signal::stored(value))
                                on_click=Callback::new(move |_| cb.run(key.clone())) />
                        }
                        .into_any(),
                        None => view! { <ListRow title=label end=RowEnd::Value(Signal::stored(value)) /> }
                            .into_any(),
                    }
                }
            })
            .collect_view();
        let notes = (!p.notes.is_empty()).then(|| {
            let rows = p
                .notes
                .iter()
                .map(|n| {
                    let mut a = FluentArgs::new();
                    a.set("who", n.author.clone().unwrap_or_default());
                    a.set("day", Day::parse(&n.at).map(|d| d.format(lang)).unwrap_or_default());
                    view! {
                        <div class="person-note">
                            <p class="t-body">{n.body.clone()}</p>
                            <p class="person-note-by t-caption">{t(lang, "person-note-by", Some(&a))}</p>
                        </div>
                    }
                })
                .collect_view();
            view! { <div class="person-notes">{rows}</div> }
        });
        let contacts = p
            .contacts
            .iter()
            .filter_map(|c| {
                let value = match c.kind.as_str() {
                    "phone" => p.phone.as_deref().map(local_phone),
                    "email" => p.email.clone(),
                    "telegram" => c.value.as_ref().map(|v| format!("\u{2066}@{v}\u{2069}")),
                    _ => c.value.clone(),
                }?;
                let on = RwSignal::new(c.public);
                Some(view! {
                    <div class="contact-row">
                        <div class="contact-text">
                            <span class="t-body">{contact_label(lang, &c.kind)}</span>
                            <span class="contact-value t-caption">{value}</span>
                        </div>
                        <crate::controls::Switch on=on label=Signal::stored(contact_label(lang, &c.kind)) />
                    </div>
                })
            })
            .collect::<Vec<_>>();
        let contact = (!contacts.is_empty()).then(|| {
            view! {
                <section class="person-contact">
                    <div class="contact-head">
                        <h2 class="t-headline">{t(lang, "person-contact", None)}</h2>
                        <span class="t-label">{t(lang, "person-public", None)}</span>
                    </div>
                    <div class="contact-rows">{contacts}</div>
                </section>
            }
        });
        view! {
            <div class="person-columns">
                <section class="person-column">
                    <SectionHeader title=tr("person-answers") />
                    <ListCard>{answers}</ListCard>
                </section>
                <section class="person-column">
                    {move || admin_error.get().map(|code| {
                        let mut a = FluentArgs::new();
                        a.set("code", code);
                        view! {
                            <p class="form-message form-message-error t-label-regular" role="alert">
                                <IconView icon=Icon::Alert size=18 />
                                <span>{t(ui.lang.get(), "posts-not-saved", Some(&a))}</span>
                            </p>
                        }
                    })}
                    {match on_add_field {
                        Some(cb) => view! { <SectionHeader title=tr("person-admin-fields") action=tr("person-add-field") on_action=cb /> }.into_any(),
                        None => view! { <SectionHeader title=tr("person-admin-fields") /> }.into_any(),
                    }}
                    <ListCard>{admin}</ListCard>
                    {posts_line.map(|l| view! { <p class="person-posts-line t-caption">{l}</p> })}
                    {(!p.notes.is_empty() || on_add_note.is_some()).then(|| match on_add_note {
                        Some(cb) => view! { <SectionHeader title=tr("person-notes") action=tr("person-add-note") on_action=cb /> }.into_any(),
                        None => view! { <SectionHeader title=tr("person-notes") /> }.into_any(),
                    })}
                    {notes}
                    {contact}
                </section>
            </div>
        }
    };

    let titles_tab = move |c: Card| {
        let lang = ui.lang.get();
        let rows = c
            .titles
            .iter()
            .map(|h| {
                let mut a = FluentArgs::new();
                a.set(
                    "since",
                    Day::parse(&h.since)
                        .map(|d| d.format(lang))
                        .unwrap_or_default(),
                );
                a.set("place", h.place.clone().unwrap_or_default());
                let key = if h.place.is_some() {
                    "people-title-since-place"
                } else if h.event.is_some() {
                    "people-title-since-event"
                } else {
                    "people-title-since"
                };
                view! {
                    <ListRow title=title_name(lang, h.builtin.as_deref(), &h.name)
                        end=RowEnd::Value(Signal::stored(t(lang, key, Some(&a)))) />
                }
            })
            .collect_view();
        let empty = c.titles.is_empty();
        view! {
            <section class="person-column">
                {match on_give_title.filter(|_| gives_titles.get()) {
                    Some(cb) => view! { <SectionHeader title=tr("people-titles") action=tr("people-give-title") on_action=cb /> }.into_any(),
                    None => view! { <SectionHeader title=tr("people-titles") /> }.into_any(),
                }}
                {if empty {
                    view! { <p class="person-empty t-body">{t(lang, "person-no-titles", None)}</p> }.into_any()
                } else {
                    view! { <ListCard>{rows}</ListCard> }.into_any()
                }}
            </section>
        }
    };

    let powers_tab = move |c: Card| {
        let lang = ui.lang.get();
        let cat = catalogue.get();
        let rows = cat
            .powers
            .iter()
            .map(|pw| {
                let held: Vec<_> = c.powers.iter().filter(|h| h.key == pw.key).collect();
                let club = held.iter().find(|h| h.event.is_none());
                let any = club.or(held.first());
                let (view_on, edit_on) = any.map(|h| (h.view, h.edit)).unwrap_or((false, false));
                let place = match (club, held.first()) {
                    (Some(_), _) => t(lang, "person-where-club", None),
                    (None, Some(h)) if held.len() == 1 && h.place.is_some() => {
                        h.place.clone().unwrap_or_default()
                    }
                    (None, Some(_)) => t(lang, "person-where-event", None),
                    _ => String::new(),
                };
                let tick = |on: bool, label: String| {
                    view! {
                        <span class="person-tick" class:person-tick-on=on role="img" aria-label=label>
                            {on.then(|| view! { <IconView icon=Icon::Check size=16 /> })}
                        </span>
                    }
                };
                let name = pw.name.pick(lang.tag()).to_string();
                view! {
                    <div class="person-power" role="row">
                        <span class="t-body" role="cell">{name}</span>
                        <span role="cell">{tick(view_on, t(lang, "people-power-view", None))}</span>
                        <span role="cell">{tick(edit_on, t(lang, "people-power-edit", None))}</span>
                        <span class="person-where t-caption" role="cell">{place}</span>
                    </div>
                }
            })
            .collect_view();
        view! {
            <section class="person-column">
                {match on_give_powers {
                    Some(cb) => view! { <SectionHeader title=tr("people-powers") action=tr("person-give-powers") on_action=cb /> }.into_any(),
                    None => view! { <SectionHeader title=tr("people-powers") /> }.into_any(),
                }}
                <div class="person-powers" role="table">
                    <div class="person-power person-power-head t-caption" role="row">
                        <span role="columnheader">{t(lang, "person-col-power", None)}</span>
                        <span role="columnheader">{t(lang, "people-power-view", None)}</span>
                        <span role="columnheader">{t(lang, "people-power-edit", None)}</span>
                        <span role="columnheader">{t(lang, "person-col-where", None)}</span>
                    </div>
                    {rows}
                </div>
            </section>
        }
    };

    let body = move || {
        match state.get() {
        PageState::Loading => view! {
            <div class="person-columns">
                <section class="person-column">{(0..6).map(|_| view! { <SkeletonRow /> }).collect_view()}</section>
                <section class="person-column">{(0..4).map(|_| view! { <SkeletonRow /> }).collect_view()}</section>
            </div>
        }
        .into_any(),
        PageState::Error(code) => {
            let mut a = FluentArgs::new();
            a.set("code", code);
            let lang = ui.lang.get();
            let body = t(lang, "person-error-body", Some(&a));
            let first = crate::shared::names::first_name(&known.get().0).to_string();
            let mut n = FluentArgs::new();
            n.set("name", first);
            let title = t(lang, "person-error", Some(&n));
            view! {
                <StateBlock icon=Icon::Alert title=Signal::stored(title) body=Signal::stored(body)
                    action=Box::new(move || view! {
                        <Button label=tr("me-retry") kind=ButtonKind::Secondary
                            on_click=Callback::new(move |_| on_retry.run(())) />
                    }.into_any()) />
            }
            .into_any()
        }
        PageState::Ready(p) => match tab.get() {
            PersonTab::Person => person_tab(*p).into_any(),
            PersonTab::Titles | PersonTab::Powers => match card.get() {
                Some(CardState::Ready(c)) => {
                    if tab.get() == PersonTab::Titles {
                        titles_tab(c).into_any()
                    } else {
                        powers_tab(c).into_any()
                    }
                }
                Some(CardState::Failed) => view! {
                    <p class="person-empty t-body">{t(ui.lang.get(), "person-card-failed", None)}</p>
                }
                .into_any(),
                _ => view! {
                    <section class="person-column">{(0..3).map(|_| view! { <SkeletonRow /> }).collect_view()}</section>
                }
                .into_any(),
            },
            PersonTab::Points => match &points_tab {
                Some(v) => v.run().into_any(),
                None => ().into_any(),
            },
            PersonTab::Log => match &log_tab {
                Some(v) => v.run().into_any(),
                None => ().into_any(),
            },
            PersonTab::Attendance => match &attendance_tab {
                Some(v) => v.run().into_any(),
                None => ().into_any(),
            },
        },
    }
    };

    view! {
        <div class="person" class:person-phone=phone class:person-alone=alone>
            <nav class="auth-nav person-nav">
                <IconButton icon=Icon::Back label=tr("go-back") on_click=Callback::new(move |()| {
                    if alone.get_untracked() { tab.set(PersonTab::Person) } else { on_back.run(()) }
                }) />
            </nav>
            {header}
            {notice.map(|n| n.run())}
            {tabs}
            {move || done.get().map(|text| view! {
                <p class="form-message form-message-success t-label-regular person-done" role="status">
                    <IconView icon=Icon::Check size=18 /><span>{text}</span>
                </p>
            })}
            <div class="person-body">{body}</div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page() -> PersonPage {
        serde_json::from_value(serde_json::json!({
            "id": "p", "full_name": "Amina Belkacem", "username": "amina.bk", "phone": "+213550412793",
            "account_since": "2026-12-01",
            "answers": [
                { "key": "student_id", "kind": "short_text", "label": { "en": "Student ID" }, "value": "202431211504", "locks": true },
                { "key": "igee_student", "kind": "yes_no", "label": { "en": "Are you an IGEE student?" }, "value": true, "locks": true },
                { "key": "level", "kind": "dropdown", "label": { "en": "Level" }, "options": [{ "value": "L3", "en": "L3" }], "value": "L3" },
                { "key": "group", "kind": "dropdown", "label": { "en": "Group" }, "follows": "level", "value": "2" },
                { "key": "knew_wameedh", "kind": "long_text", "label": { "en": "What did you know?" }, "value": "A lot", "locks": true }
            ],
            "admin": [
                { "key": "gender", "kind": "choice", "label": { "en": "Gender" }, "options": [{ "value": "female", "en": "Female" }], "value": "female" },
                { "key": "member_card", "kind": "short_text", "label": { "en": "Member card" }, "value": "W-0142" },
                { "key": "joined", "kind": "month", "label": { "en": "Joined the club" }, "value": "2025-10" }
            ]
        }))
        .unwrap()
    }

    #[test]
    fn the_line_uses_joined_and_the_card() {
        assert_eq!(
            page_line(Lang::En, &page()),
            "\u{2066}@amina.bk\u{2069}. L3, group 2. Member since October 2025. W-\u{2060}0142"
                .replace("L3, group 2", "\u{2068}L3\u{2069}, group \u{2068}2\u{2069}")
                .replace("October 2025", "\u{2068}October 2025\u{2069}")
        );
    }

    #[test]
    fn answers_merge_level_and_group_and_shorten_labels() {
        let rows = answer_rows(Lang::En, &page());
        let labels: Vec<&str> = rows.iter().map(|r| r.label.as_str()).collect();
        assert_eq!(
            labels,
            [
                "Username",
                "Phone",
                "Student ID",
                "IGEE student",
                "Level and group",
                "What she knew about Wameedh"
            ]
        );
        assert_eq!(rows[1].value, "0550 41 27 93");
        assert_eq!(rows[5].value, "Locked. Unlock");
        // Whatever its label says there, a locked answer opens its unlock.
        let keys: Vec<_> = rows.iter().filter_map(|r| r.locked.as_deref()).collect();
        assert_eq!(keys, ["student_id", "igee_student", "knew_wameedh"]);
    }

    #[test]
    fn a_file_answer_opens_and_a_locked_one_unlocks_beside_it() {
        let mut p = page();
        p.answers = serde_json::from_value(serde_json::json!([
            { "key": "cv", "kind": "file", "label": { "en": "CV" }, "locks": true,
              "value": { "id": "f1", "name": "cv.pdf", "mime": "application/pdf", "size": 9 } }
        ]))
        .unwrap();
        let rows = answer_rows(Lang::En, &p);
        let [.., unlock, file] = rows.as_slice() else {
            panic!("two rows")
        };
        assert_eq!(
            (unlock.locked.as_deref(), unlock.file.as_deref()),
            (Some("cv"), None)
        );
        assert_eq!(
            (file.locked.as_deref(), file.file.as_deref()),
            (None, Some("f1"))
        );
    }
}

/// The debug page `#person-<state>`: Figma's Amina Belkacem (73:13663) in each state:
/// full, titles, powers, loading, error, long.
#[cfg(debug_assertions)]
#[component]
pub fn PersonPreview(state: String) -> impl IntoView {
    use crate::screens::shell::{PcShell, Tool, use_pc};
    let ui = expect_context::<Ui>();
    let ar = ui.lang.get_untracked() == Lang::Ar;
    let long = state == "long";
    let name = if long {
        "Mohamed El Amine Abderrahmane Benabdelmoumene"
    } else if ar {
        "أمينة بلقاسم"
    } else {
        "Amina Belkacem"
    };
    let page: PersonPage = serde_json::from_value(serde_json::json!({
        "id": "p2", "full_name": name, "username": "amina.bk", "phone": "+213550412793",
        "email": "amina.bk@gmail.com", "account_since": "2025-10-04",
        "answers": [
            { "key": "student_id", "kind": "short_text", "label": { "en": "Student ID" }, "value": "202431211504", "locks": true },
            { "key": "igee_student", "kind": "yes_no", "label": { "en": "Are you an IGEE student?" }, "value": true, "locks": true },
            { "key": "level", "kind": "dropdown", "label": { "en": "Level" }, "options": [{ "value": "L3", "en": "L3" }], "value": "L3" },
            { "key": "group", "kind": "dropdown", "label": { "en": "Group" }, "follows": "level", "value": "2" },
            { "key": "heard_from", "kind": "short_text", "label": { "en": "Where did you hear about the app?" },
              "value": if ar { "صديقة" } else { "A friend" }, "locks": true },
            { "key": "knew_wameedh", "kind": "long_text", "label": { "en": "What did you know about Wameedh before?" }, "value": "…", "locks": true }
        ],
        "admin": [
            { "key": "gender", "kind": "choice", "label": { "en": "Gender", "fr": "Genre", "ar": "الجنس" },
              "options": [{ "value": "female", "en": "Female", "fr": "Femme", "ar": "أنثى" }], "value": "female" },
            { "key": "member_card", "kind": "short_text", "label": { "en": "Member card", "fr": "Carte de membre", "ar": "بطاقة العضو" }, "value": "W-0142" },
            { "key": "joined", "kind": "month", "label": { "en": "Joined the club", "fr": "A rejoint le club", "ar": "انضم إلى النادي" }, "value": "2025-10" },
            if matches!(state.as_str(), "postson" | "postslog") {
                serde_json::json!({ "key": "no_posts", "kind": "switch", "label": { "en": "Doesn’t want to appear in posts", "fr": "Ne veut pas apparaître dans les publications", "ar": "لا يريد الظهور في المنشورات" }, "value": true,
                  "reason": "Told the media team during session 2 of Embedded Systems", "set_by": "Rania Saidi", "via_media": true, "since": "2026-12-08" })
            } else {
                serde_json::json!({ "key": "no_posts", "kind": "switch", "label": { "en": "Doesn’t want to appear in posts", "fr": "Ne veut pas apparaître dans les publications", "ar": "لا يريد الظهور في المنشورات" }, "value": false })
            }
        ],
        "notes": [
            { "id": "n1", "body": if ar { "موثوقة جدًا في طاولة الإعلام يوم الأبواب المفتوحة. اطلبوها لروبوكو 2027." } else if long { "Very reliable at the media table during the open day, stayed until the end to pack the cameras and the tripods, and trained two new members on the lights. Ask her for Roboko 2027, and for the photo wall at the next exposition." } else { "Very reliable at the media table during the open day. Ask her for Roboko 2027." },
              "author": if ar { "ياسين والي" } else { "Yacine Ouali" }, "at": "2026-11-14" },
            { "id": "n2", "body": if ar { "تريد الانتقال إلى فريق المشاريع في السداسي القادم." } else { "Wants to move to the projects team next semester." },
              "author": "abdallah", "at": "2026-12-02" }
        ],
        "contacts": [
            { "kind": "phone", "public": false }, { "kind": "email", "public": false },
            { "kind": "linkedin", "value": "linkedin.com/in/amina-belkacem", "public": true },
            { "kind": "telegram", "value": "amina_bk", "public": false }
        ]
    }))
    .unwrap();
    let card: Card = serde_json::from_value(serde_json::json!({
        "titles": [{ "name": "Media team", "builtin": "media_team", "since": "2026-10-01" }],
        "powers": [
            { "key": "media_upload", "view": true, "edit": true },
            { "key": "workshops", "event": "e1", "place": "Embedded Systems", "view": true, "edit": false },
            { "key": "check_in", "event": "e1", "place": "Embedded Systems", "view": true, "edit": true }
        ]
    }))
    .unwrap();
    let catalogue: Catalogue = serde_json::from_value(serde_json::json!({
        "groups": [],
        "powers": [
            { "key": "media_upload", "sort": 1, "per_event": true, "grp": "media",
              "name": { "en": "Upload workshop media", "fr": "Publier les médias des ateliers", "ar": "رفع وسائط الورشات" } },
            { "key": "workshops", "sort": 2, "per_event": true, "grp": "workshops",
              "name": { "en": "Workshops", "fr": "Ateliers", "ar": "الورشات" } },
            { "key": "people", "sort": 3, "per_event": false, "grp": "people",
              "name": { "en": "People", "fr": "Personnes", "ar": "الأشخاص" } },
            { "key": "check_in", "sort": 4, "per_event": true, "grp": "workshops",
              "name": { "en": "Check-in", "fr": "Pointage", "ar": "تسجيل الحضور" } },
            { "key": "project_tickets", "sort": 5, "per_event": false, "grp": "projects",
              "name": { "en": "Answer project tickets", "fr": "Répondre aux tickets des projets", "ar": "الرد على تذاكر المشاريع" } },
            { "key": "pictures", "sort": 6, "per_event": false, "grp": "media",
              "name": { "en": "Media", "fr": "Média", "ar": "الإعلام" } }
        ]
    }))
    .unwrap();
    let pstate = match state.as_str() {
        "loading" => PageState::Loading,
        "error" => PageState::Error("D-503".into()),
        _ => PageState::Ready(Box::new(page)),
    };
    let tab = RwSignal::new(match state.as_str() {
        "titles" => PersonTab::Titles,
        "powers" => PersonTab::Powers,
        "points" | "givestar" | "stargiven" | "takeback" => PersonTab::Points,
        "log" | "postslog" | "note" => PersonTab::Log,
        s if s.starts_with("came") => PersonTab::Attendance,
        _ => PersonTab::Person,
    });
    // P0.49: Figma's three stars and 340 points.
    use crate::screens::stars::{GiveStarSheet, PointsAndStars, StarsState, TakeBackSheet};
    let stars: wameedh_supa::stars::PersonStars = serde_json::from_value(serde_json::json!({
        "points": { "checkins": 41, "checkin_points": 205, "tickets": 6, "ticket_points": 90,
                    "volunteering": 3, "volunteering_points": 45 },
        "stars": [
            { "id": "s1", "count": 2, "by": "Nour Hamidi", "at": "2026-12-01" },
            { "id": "s2", "count": 1, "by": "Abdallah Attia", "at": "2026-11-25" },
            { "id": "s3", "count": 3, "by": "Yacine Ouali", "at": "2026-11-09" }
        ],
        "gives": true
    }))
    .unwrap();
    let stars = StoredValue::new(stars);
    let star_msg = (state == "stargiven").then(|| crate::screens::past_years::YearMessage {
        ok: true,
        text: "2 stars given. Amina gets a note in Inbox".into(),
    });
    let give_open = RwSignal::new(state == "givestar");
    let take_open = RwSignal::new(state == "takeback");
    let full_name = Signal::stored(name.to_string());
    let points_tab = ViewFn::from(move || {
        view! {
            <PointsAndStars state=Signal::stored(StarsState::Ready(stars.get_value()))
                message=Signal::stored(star_msg.clone()) name=full_name
                on_give=Callback::new(|_| ()) on_take_back=Callback::new(|_| ()) on_retry=Callback::new(|_| ()) />
            <GiveStarSheet open=give_open name=full_name busy=Signal::stored(false) on_give=Callback::new(|_| ())
                start=("Ran the photo booth alone at the open day", 2) />
            <TakeBackSheet open=take_open name=full_name count=2u32 busy=Signal::stored(false) on_take_back=Callback::new(|_| ()) />
        }
    });
    let points_tab = StoredValue::new(points_tab);
    // P0.31 Log tab (73:14156), with the posts entry on top once switched on (174:80528).
    use crate::screens::person_log::{LogNoteSheet, LogState, PersonLog, PostsReasonSheet};
    let mut entries = vec![
        serde_json::json!({ "id": 3, "at": "2026-12-03 10:00", "kind": "suspended", "by": "Yacine Ouali",
            "until": "2027-01-03", "note": "Talked to her first; she agreed." }),
        serde_json::json!({ "id": 2, "at": "2026-10-01 09:00", "kind": "power_given", "by": "abdallah",
            "power": "pictures", "view": true, "edit": true }),
        serde_json::json!({ "id": 1, "at": "2026-11-12 18:00", "kind": "answer_unlocked", "by": "abdallah",
            "question": { "en": "what she knew about Wameedh", "fr": "ce qu’elle savait de Wameedh", "ar": "ما كانت تعرفه عن وميض" },
            "note": "Typo; she emailed wameedh.sc@gmail.com" }),
    ];
    if state == "postslog" {
        entries.insert(0, serde_json::json!({ "id": 4, "at": "2026-12-08 16:20", "kind": "posts_on", "by": "Rania Saidi",
            "reason": "told the media team during session 2 of Embedded Systems" }));
    }
    let entries: Vec<wameedh_supa::people::AuditEntry> =
        serde_json::from_value(serde_json::Value::Array(entries)).unwrap();
    let log_entries = StoredValue::new(entries);
    let log_catalogue = catalogue.clone();
    let note_open = RwSignal::new(state == "note");
    let log_tab = StoredValue::new(ViewFn::from(move || {
        view! {
            <PersonLog state=Signal::stored(LogState::Ready(log_entries.get_value()))
                catalogue=Signal::stored(log_catalogue.clone()) notes=true
                on_note=Callback::new(|_| ()) on_retry=Callback::new(|_| ()) phone=!use_pc().get_untracked() />
            <LogNoteSheet open=note_open start="" busy=Signal::stored(false) on_save=Callback::new(|_| ()) />
        }
    }));
    // P8.04 Attendance (301:121546), correcting one (301:121797), nothing yet, loading, error.
    let came_tab = {
        use crate::screens::person_attendance::{AttendanceState, FixForm, PersonAttendance};
        let form = FixForm::new();
        let sample = crate::debug::came_sample(ui.lang.get_untracked());
        if matches!(state.as_str(), "camefix" | "camenotsaved") {
            form.start(sample.events.last().expect("a session"));
            form.justified(match ui.lang.get_untracked() {
                Lang::En => "Sick, told Yacine the day after",
                Lang::Fr => "Malade, l’a dit à Yacine le lendemain",
                Lang::Ar => "مرض، أُعلم ياسين في اليوم التالي",
            });
            form.failed
                .set((state == "camenotsaved").then(|| "D-500".into()));
        }
        let st = match state.as_str() {
            "cameloading" => AttendanceState::Loading,
            "cameerror" => AttendanceState::Error("D-503".into()),
            "camenone" => AttendanceState::Ready(Default::default()),
            _ => AttendanceState::Ready(sample),
        };
        ViewFn::from(move || {
            view! {
                <PersonAttendance state=Signal::stored(st.clone()) form=form
                    first=Signal::stored(if ar { "أمينة".to_string() } else { "Amina".to_string() })
                    gender=Signal::stored(Some("female".to_string())) offline=Signal::stored(false)
                    this_year=2026 on_fix=Callback::new(|_| ()) on_retry=Callback::new(|_| ())
                    phone=!use_pc().get_untracked() />
            }
        })
    };
    let came_tab = StoredValue::new(came_tab);
    // "Doesn't want to appear in posts": the reason (174:79936), not saved (174:80332).
    let posts = RwSignal::new(matches!(state.as_str(), "posts" | "postson" | "postslog"));
    let posts_open = RwSignal::new(state == "posts");
    let posts_error = Signal::stored((state == "postserror").then(|| "D-500".to_string()));
    let posts_sheet = move || {
        view! {
            <PostsReasonSheet open=posts_open first=Signal::stored(if ar { "أمينة".to_string() } else { "Amina".to_string() })
                busy=Signal::stored(false) on_save=Callback::new(|_| ()) on_cancel=Callback::new(|_| ())
                start="Told the media team during session 2 of Embedded Systems" />
        }
    };
    // P0.31 with Send a notification (242:112870) and once sent (242:113261).
    let notify_open = RwSignal::new(state == "notify");
    let done = Signal::stored(
        (state == "sent").then(|| "Sent to Amina. It\u{2019}s in their Inbox".to_string()),
    );
    let notify = move || {
        use crate::screens::notify::SendNotification;
        use wameedh_supa::notify::{Draft, Piece};
        notify_open.get().then(|| {
            let body = vec![
                Piece { t: "You missed sessions 4, 5 and 6 with no justification. ".into(), ..Piece::default() },
                Piece { t: "One more".into(), b: true, ..Piece::default() },
                Piece { t: " and the certificate isn\u{2019}t possible. Tell your mentor if something is wrong.".into(), ..Piece::default() },
            ];
            view! {
                <SendNotification to="Amina Belkacem".to_string() count=1u32
                    state=Signal::stored(crate::screens::notify::NotifyState::Editing) phone=false
                    on_send=Callback::new(|_| ()) on_back=Callback::new(move |_| notify_open.set(false))
                    dialog=notify_open
                    initial=Draft { tone: "warning".into(), title: "You missed 3 sessions of Embedded Systems".into(), body, by_email: false } />
            }
        })
    };
    let nothing = Callback::new(|_| ());
    // P0.31 fill a field (747:487): Gender, open.
    let gender = match &pstate {
        PageState::Ready(p) => p.admin.iter().find(|f| f.key == "gender").cloned(),
        _ => None,
    };
    // Or a field that takes a file, with one and without.
    let gender = if state.starts_with("fill") && state != "fill" {
        serde_json::from_value(serde_json::json!({
            "key": "form", "kind": "file", "label": { "en": "Signed form", "fr": "Formulaire signé", "ar": "الاستمارة الموقّعة" },
            "value": (state == "fillfile").then(|| serde_json::json!({ "id": "f1", "name": "signed-form.pdf", "mime": "application/pdf", "size": 180_000 })),
        }))
        .ok()
    } else {
        gender
    };
    let gender = StoredValue::new(gender);
    let fill_open = RwSignal::new(matches!(state.as_str(), "fill" | "fillfile" | "fillnofile"));
    let fill_sheet = move || {
        view! {
            <crate::screens::fill_field::FillFieldSheet open=fill_open field=Signal::stored(gender.get_value())
                name=Signal::stored(name.to_string()) busy=Signal::stored(false) files=crate::screens::ticket_files::Files::new()
                on_send=Callback::new(|_| ()) on_open=Callback::new(|_| ()) on_save=Callback::new(|_| ()) />
        }
    };
    let pstate = StoredValue::new(pstate);
    let card = StoredValue::new(card);
    let catalogue = StoredValue::new(catalogue);
    let no_photo = Signal::stored(None::<String>);
    let known = Signal::stored((
        name.to_string(),
        if ar {
            "\u{2066}@amina.bk\u{2069}. L3، الفوج 2. عضو منذ أكتوبر 2025. W-\u{2060}0142"
                .to_string()
        } else {
            "\u{2066}@amina.bk\u{2069}. L3, group 2. Member since October 2025. W-\u{2060}0142"
                .to_string()
        },
    ));
    let screen = move |phone: bool| {
        view! {
            <Person state=pstate.get_value() card=Some(CardState::Ready(card.get_value()))
                catalogue=catalogue.get_value() tab=tab known=known photo=no_photo phone=phone
                on_back=nothing on_retry=nothing on_star=nothing on_notify=nothing
                on_close_account=nothing closes=true on_suspend=nothing suspends=true on_give_title=nothing gives_titles=true on_give_powers=nothing
                on_add_field=nothing on_add_note=nothing on_fill=Callback::new(move |_| fill_open.set(true))
                points_tab=points_tab.get_value() done=done
                log_tab=log_tab.get_value() attendance_tab=came_tab.get_value() posts=posts admin_error=posts_error />
            {notify}
            {posts_sheet}
            {fill_sheet}
        }
    };
    let pc = use_pc();
    let tools = Signal::stored(vec![
        Tool::People,
        Tool::WorkshopManagement,
        Tool::CheckIn,
        Tool::Media,
        Tool::Logistics,
    ]);
    view! {
        <Show when=move || pc.get() fallback=move || view! { <div class="edit-phone">{screen(true)}</div> }>
            <PcShell expanded=RwSignal::new(true) tools=tools selected=RwSignal::new("people")>
                {screen(false)}
            </PcShell>
        </Show>
    }
}
