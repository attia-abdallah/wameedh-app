//! P2.19 Results to send (391:56228, phone 391:60170): who was decided and hasn't heard yet,
//! by group, the message each group reads, a person's own message, and sending. What it does
//! is app/results.rs.

use std::collections::HashMap;

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::applications::Standing;
use wameedh_supa::results::{Decided, Message, Results as All};

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, ChoiceMenu, IconButton, ListCard, ListRow, RowEnd, SkeletonRow, StateBlock,
    Switch, TextArea, TextField,
};
use crate::i18n::t;
use crate::icons::Icon;
use crate::screens::applications::message;
use crate::screens::contacts::{not_loaded, offline_line};
use crate::shared::load::Load;

pub type ResultsState = Load<All>;

pub const GROUPS: [Standing; 3] = [Standing::Accepted, Standing::Waiting, Standing::Declined];

/// Whose message is open.
#[derive(Clone, Debug, PartialEq)]
pub enum To {
    Group(Standing),
    /// An application's id.
    One(String),
}

/// The words being written, kept while the page is turned or another page is open.
#[derive(Clone, Copy)]
pub struct Look {
    pub group: RwSignal<Standing>,
    /// The message open; on a phone, nothing until a row is pressed.
    pub to: RwSignal<Option<To>>,
    pub subject: RwSignal<String>,
    pub body: RwSignal<String>,
    pub preview: RwSignal<bool>,
    pub saving: RwSignal<bool>,
    /// The code of what wasn't saved or sent.
    pub failed: RwSignal<Option<(&'static str, String)>>,
    /// Emails gone of all of them, while they go.
    pub sending: RwSignal<Option<(u32, u32)>>,
    pub asking: RwSignal<bool>,
    /// "45 results sent".
    pub sent: RwSignal<Option<u32>>,
}

impl Look {
    pub fn new() -> Self {
        Self {
            group: RwSignal::new(Standing::Accepted),
            to: RwSignal::new(None),
            subject: RwSignal::new(String::new()),
            body: RwSignal::new(String::new()),
            preview: RwSignal::new(false),
            saving: RwSignal::new(false),
            failed: RwSignal::new(None),
            sending: RwSignal::new(None),
            asking: RwSignal::new(false),
            sent: RwSignal::new(None),
        }
    }
    /// Another workshop; emails still going keep going.
    pub fn clear(&self) {
        self.group.set(Standing::Accepted);
        self.to.set(None);
        self.preview.set(false);
        self.saving.set(false);
        self.failed.set(None);
        self.sent.set(None);
    }
    pub fn written(&self) -> Message {
        Message {
            subject: self.subject.get_untracked().trim().to_string(),
            body: self.body.get_untracked().trim().to_string(),
        }
    }
}

#[derive(Clone, Copy)]
pub struct Acts {
    pub on_hold: Callback<bool>,
    /// Keeps the message open now.
    pub on_save: Callback<()>,
    /// "Use the group message".
    pub on_group_message: Callback<String>,
    /// Everyone, or one group.
    pub on_send: Callback<Option<Standing>>,
    pub on_again: Callback<()>,
    /// The emails a closed app left.
    pub on_rest: Callback<()>,
    pub on_retry: Callback<()>,
    pub on_back: Callback<()>,
}

/// The fields as the reader's language names them, and as they are kept.
fn fields(lang: Lang) -> [(&'static str, String); 3] {
    ["first_name", "full_name", "place"].map(|k| {
        let words = t(lang, &format!("rs-field-{}", k.replace('_', "-")), None);
        (k, format!("{{{words}}}"))
    })
}

/// `{first_name}` as the organiser reads it, `{first name}`.
pub fn shown(lang: Lang, words: &str) -> String {
    fields(lang).iter().fold(words.to_string(), |s, (k, name)| {
        s.replace(&format!("{{{k}}}"), name)
    })
}

/// As it is kept, whatever the language it was written in.
pub fn kept_fields(words: &str) -> String {
    [Lang::En, Lang::Fr, Lang::Ar]
        .into_iter()
        .flat_map(fields)
        .fold(words.to_string(), |s, (k, name)| {
            s.replace(&name, &format!("{{{k}}}"))
        })
}

fn first_name(name: &str) -> &str {
    name.split_whitespace().next().unwrap_or(name)
}

/// The fields filled in for one person, as the database does it.
fn filled(words: &str, p: &Decided) -> String {
    let place = p.place.map(|n| n.to_string()).unwrap_or_default();
    let mut out = String::new();
    let mut rest = words;
    while let Some(i) = rest.find('{') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        let known = [
            ("{first_name}", first_name(&p.name)),
            ("{full_name}", p.name.trim()),
            ("{place}", &place),
        ]
        .into_iter()
        .find(|(k, _)| rest.starts_with(k));
        match known {
            Some((k, v)) => {
                out.push_str(v);
                rest = &rest[k.len()..];
            }
            None => {
                out.push('{');
                rest = &rest[1..];
            }
        }
    }
    out + rest
}

/// "Sun 14 Dec, 10:00, room B12".
fn first_session(lang: Lang, all: &All) -> Option<String> {
    let s = all.first.as_ref()?;
    let comma = if lang == Lang::Ar { "، " } else { ", " };
    let mut parts = vec![Day::parse(&s.day)?.short_with_weekday(lang)];
    parts.extend(s.starts.clone());
    parts.extend(s.room.as_ref().map(|r| {
        let mut a = FluentArgs::new();
        a.set("room", r.clone());
        t(lang, "rs-room", Some(&a))
    }));
    Some(parts.join(comma))
}

/// What a group reads unless somebody wrote something else.
fn usual(lang: Lang, all: &All, to: Standing) -> Message {
    let mut a = FluentArgs::new();
    a.set("name", all.name.clone());
    a.set("applied", all.applied);
    a.set("first", first_session(lang, all).unwrap_or_default());
    a.set("seats", all.seats.unwrap_or_default());
    let over = all.seats.is_some_and(|s| all.applied > s);
    let (subject, words) = match to {
        Standing::Accepted => (
            "rs-accepted-subject",
            if all.first.is_some() {
                "rs-accepted-words"
            } else {
                "rs-accepted-words-soon"
            },
        ),
        Standing::Waiting => ("rs-waiting-subject", "rs-waiting-words"),
        _ => (
            "rs-declined-subject",
            if over {
                "rs-declined-words"
            } else {
                "rs-declined-words-few"
            },
        ),
    };
    let hello = kept_fields(&t(lang, "rs-hello", None));
    let end = t(
        lang,
        if to == Standing::Accepted {
            "rs-see-you"
        } else {
            "rs-the-team"
        },
        None,
    );
    let clean = |s: String| s.replace(['\u{2068}', '\u{2069}'], "");
    Message {
        subject: clean(t(lang, subject, Some(&a))),
        body: clean(format!(
            "{hello}\n\n{}\n\n{end}",
            kept_fields(&t(lang, words, Some(&a)))
        )),
    }
}

/// What a group reads, as kept.
pub fn group_message(lang: Lang, all: &All, to: Standing) -> Message {
    all.messages
        .get(to.key())
        .cloned()
        .unwrap_or_else(|| usual(lang, all, to))
}

/// What every group reads: sent along, so the words seen are the words sent.
pub fn every_message(lang: Lang, all: &All) -> HashMap<String, Message> {
    GROUPS
        .into_iter()
        .map(|g| (g.key().to_string(), group_message(lang, all, g)))
        .collect()
}

/// What is in the fields when this message opens, in the organiser's words.
pub fn open_message(lang: Lang, all: &All, to: &To) -> Message {
    let kept = match to {
        To::Group(g) => group_message(lang, all, *g),
        To::One(id) => match all.people.iter().find(|p| p.id == *id) {
            Some(Decided { own: Some(m), .. }) => m.clone(),
            Some(p) => {
                let m = group_message(lang, all, p.status);
                Message {
                    subject: filled(&m.subject, p),
                    body: filled(&m.body, p),
                }
            }
            None => Message::default(),
        },
    };
    Message {
        subject: shown(lang, &kept.subject),
        body: shown(lang, &kept.body),
    }
}

fn group_key(g: Standing) -> &'static str {
    match g {
        Standing::Waiting => "waiting",
        Standing::Declined => "declined",
        _ => "accepted",
    }
}

/// Under the title: how many are decided, going, left.
fn state_line(lang: Lang, all: &All, look: Look) -> String {
    let mut a = FluentArgs::new();
    let e = all.emails;
    let pending = all.pending();
    let key = if let Some((n, of)) = look.sending.get() {
        a.set("n", n);
        a.set("all", of);
        "rs-sending"
    } else if pending > 0 {
        a.set("n", pending);
        if pending == all.people.len() {
            "rs-none-sent"
        } else {
            "rs-to-send"
        }
    } else if e.failed > 0 {
        a.set("n", e.failed);
        "rs-emails-again"
    } else if e.later > 0 {
        a.set("n", e.sent);
        a.set("later", e.later);
        "rs-emails-later"
    } else if e.waiting > 0 {
        a.set("n", e.waiting);
        "rs-emails-left"
    } else {
        "rs-nothing-left"
    };
    format!("\u{2068}{}\u{2069}. {}", all.name, t(lang, key, Some(&a)))
}

/// What just happened, or what is wrong.
fn banner(lang: Lang, all: &All, look: Look) -> Option<AnyView> {
    let mut a = FluentArgs::new();
    if let Some((key, code)) = look.failed.get() {
        a.set("code", code);
        return Some(message(
            "form-message-error",
            Icon::Alert,
            t(lang, key, Some(&a)),
        ));
    }
    if look.sending.get().is_some() {
        return None;
    }
    let e = all.emails;
    if e.failed > 0 {
        a.set("n", e.failed);
        return Some(message(
            "form-message-error",
            Icon::Alert,
            t(lang, "rs-not-emailed", Some(&a)),
        ));
    }
    if e.later > 0 {
        a.set("n", e.later);
        return Some(message("", Icon::Alert, t(lang, "rs-limit", Some(&a))));
    }
    let n = look.sent.get()?;
    a.set("n", n);
    Some(message(
        "form-message-success",
        Icon::Check,
        t(lang, "rs-sent", Some(&a)),
    ))
}

#[component]
pub fn ResultsPage(
    #[prop(into)] state: Signal<ResultsState>,
    look: Look,
    acts: Acts,
    #[prop(into)] offline: Signal<bool>,
    #[prop(into)] loaded_at: Signal<Option<String>>,
    phone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |key: &'static str| Signal::derive(move || t(ui.lang.get(), key, None));
    let all = Memo::new(move |_| match state.get() {
        Load::Ready(a) => a,
        _ => All::default(),
    });
    let ready = Memo::new(move |_| state.with(|s| matches!(s, Load::Ready(_))));
    let may = Memo::new(move |_| all.with(|a| a.may_send));
    let still =
        Signal::derive(move || offline.get() || look.sending.get().is_some() || look.asking.get());

    // The switch follows the database, and asks it.
    let hold = RwSignal::new(true);
    Effect::new(move |_| {
        let now = all.with(|a| a.hold);
        if ready.get() && hold.get_untracked() != now {
            hold.set(now);
        }
    });
    Effect::new(move |was: Option<bool>| {
        let now = hold.get();
        if was.is_some_and(|w| w != now) && all.with_untracked(|a| a.hold) != now {
            acts.on_hold.run(now);
        }
        now
    });

    // On PC a message is always open: the group's, until a person is picked.
    let to = Memo::new(move |_| {
        look.to
            .get()
            .or_else(|| (!phone).then(|| To::Group(look.group.get())))
    });
    let person = Memo::new(move |_| match to.get() {
        Some(To::One(id)) => all.with(|a| a.people.iter().find(|p| p.id == id).cloned()),
        _ => None,
    });
    // What the open message says when nobody is writing in it.
    let saved = Memo::new(move |_| {
        let lang = ui.lang.get();
        let to = to.get()?;
        Some((
            to.clone(),
            lang.tag(),
            all.with(|a| open_message(lang, a, &to)),
        ))
    });
    Effect::new(move |was: Option<Option<(To, &'static str, Message)>>| {
        let now = saved.get();
        if let Some((to, lang, m)) = &now {
            let same = was
                .as_ref()
                .and_then(Option::as_ref)
                .is_some_and(|w| w.0 == *to && w.1 == *lang && look.written() != w.2);
            // Somebody is writing here: what was read again doesn't replace their words.
            if !same {
                look.subject.set(m.subject.clone());
                look.body.set(m.body.clone());
            }
        }
        now
    });
    let changed = Memo::new(move |_| {
        let (s, b) = (look.subject.get(), look.body.get());
        saved
            .get()
            .is_some_and(|(_, _, m)| s.trim() != m.subject.trim() || b.trim() != m.body.trim())
    });
    let empty = move || {
        look.subject.with(|s| s.trim().is_empty()) || look.body.with(|b| b.trim().is_empty())
    };

    let groups = move || {
        let lang = ui.lang.get();
        GROUPS
            .into_iter()
            .map(|g| {
                let mut a = FluentArgs::new();
                a.set("n", all.with(|a| a.group(g).len()));
                let key = format!("rs-{}{}", group_key(g), if phone { "-short" } else { "" });
                let on = move || look.group.get() == g;
                view! {
                    <button type="button" role="tab" class="view t-label"
                        aria-selected=move || if on() { "true" } else { "false" }
                        on:click=move |_| {
                            acts.on_save.run(());
                            look.group.set(g);
                            look.preview.set(false);
                            look.to.set(None);
                        }>{t(lang, &key, Some(&a))}</button>
                }
            })
            .collect_view()
    };
    let open = move |to: To| {
        Callback::new(move |()| {
            // Leaving a message keeps its words.
            acts.on_save.run(());
            look.preview.set(false);
            look.to.set(Some(to.clone()));
        })
    };
    let caption = move |lang: Lang, p: &Decided| {
        let mut a = FluentArgs::new();
        let mut parts = Vec::new();
        if let Some(n) = p.place {
            a.set("n", n);
            parts.push(t(lang, "rs-place", Some(&a)));
        } else {
            match (&p.level, &p.group) {
                (Some(l), Some(g)) => {
                    a.set("level", l.clone());
                    a.set("group", g.clone());
                    parts.push(t(lang, "people-level-group", Some(&a)));
                }
                (Some(l), None) => parts.push(l.clone()),
                _ => {}
            }
        }
        if p.own.is_some() {
            parts.push(t(lang, "rs-own", None));
        }
        parts.join(". ")
    };
    let rows = move || {
        let lang = ui.lang.get();
        let g = look.group.get();
        let people: Vec<Decided> = all.with(|a| a.group(g).into_iter().cloned().collect());
        if people.is_empty() {
            return view! { <p class="apl-none t-body">{t(lang, "rs-none-here", None)}</p> }
                .into_any();
        }
        view! {
            <ListCard>
                {phone.then(|| view! {
                    <ListRow title=t(lang, &format!("rs-to-{}", group_key(g)), None)
                        caption=shown(lang, &all.with(|a| group_message(lang, a, g)).subject)
                        end=RowEnd::Chevron on_click=open(To::Group(g)) />
                })}
                {people.into_iter().map(|p| view! {
                    <ListRow title=p.name.clone() caption=caption(lang, &p) end=RowEnd::Chevron
                        on_click=open(To::One(p.id.clone())) />
                }).collect_view()}
            </ListCard>
        }
        .into_any()
    };
    let send = move || {
        may.get().then(|| {
            let lang = ui.lang.get();
            let (pending, e, n) = all.with(|a| (a.pending(), a.emails, a.people.len()));
            let mut a = FluentArgs::new();
            let (key, run): (_, Callback<()>) = if pending > 0 {
                a.set("n", pending);
                ("rs-send", Callback::new(move |()| acts.on_send.run(None)))
            } else if e.failed > 0 {
                a.set("n", e.failed);
                ("rs-send-again", acts.on_again)
            } else if e.waiting > 0 && look.sending.get().is_none() {
                a.set("n", e.waiting);
                ("rs-send-rest", acts.on_rest)
            } else {
                a.set("n", n);
                ("rs-send", Callback::new(|()| ()))
            };
            let idle = key == "rs-send" && pending == 0;
            let g = look.group.get();
            let part = all.with(|a| a.group(g).len());
            view! {
                <Button label=t(lang, key, Some(&a)) busy=look.asking
                    disabled=Signal::derive(move || still.get() || idle) on_click=run />
                {(!phone && pending > part && part > 0).then(|| view! {
                    <Button label=t(lang, &format!("rs-only-{}", group_key(g)), None) kind=ButtonKind::Quiet
                        disabled=still on_click=Callback::new(move |()| acts.on_send.run(Some(g))) />
                })}
            }
        })
    };
    let hold_row = move || {
        view! {
            <div class="rs-hold">
                <span class="t-body">{tr("rs-hold")}</span>
                <Switch on=hold label=tr("rs-hold") disabled=Signal::derive(move || offline.get() || !may.get()) />
            </div>
        }
    };
    let note_offline = move || {
        (offline.get() && ready.get()).then(|| offline_line(ui.lang.get(), loaded_at.get()))
    };
    let list = move || {
        match state.get() {
        Load::Loading => view! {
            <ListCard>{(0..5).map(|_| view! { <SkeletonRow /> }).collect_view()}</ListCard>
        }
        .into_any(),
        Load::Error(code) => not_loaded(ui.lang.get(), "rs-error", code, acts.on_retry),
        Load::Ready(_) if all.with(|a| a.people.is_empty()) => view! {
            {hold_row()}
            <StateBlock icon=Icon::Inbox title=t(ui.lang.get(), "rs-empty", None) body=t(ui.lang.get(), "rs-empty-body", None) />
        }
        .into_any(),
        Load::Ready(_) => view! {
            {hold_row()}
            <div class="views" role="tablist">{groups}</div>
            {rows}
            {(!phone).then(|| view! { <div class="apl-actions rs-send">{send}</div> })}
        }
        .into_any(),
    }
    };
    let line = move || {
        ready
            .get()
            .then(|| view! { <p class="apl-sub rs-sub t-body">{all.with(|a| state_line(ui.lang.get(), a, look))}</p> })
    };
    let banner_now = move || {
        ready
            .get()
            .then(|| all.with(|a| banner(ui.lang.get(), a, look)))
            .flatten()
    };

    let title = move || {
        let lang = ui.lang.get();
        match (to.get(), person.get()) {
            (Some(To::Group(g)), _) => t(lang, &format!("rs-to-{}", group_key(g)), None),
            (_, Some(p)) => {
                let mut a = FluentArgs::new();
                a.set("name", p.name);
                t(lang, "rs-ones", Some(&a))
            }
            _ => String::new(),
        }
    };
    let about = move || {
        let lang = ui.lang.get();
        match person.get() {
            Some(p) => {
                let mut a = FluentArgs::new();
                a.set("name", first_name(&p.name).to_string());
                t(lang, "rs-ones-line", Some(&a))
            }
            None if phone => t(lang, "rs-line-short", None),
            None => t(lang, "rs-line", None),
        }
    };
    // Who the preview is filled in for: the person open, or the first of the group.
    let example = Memo::new(move |_| {
        person
            .get()
            .or_else(|| all.with(|a| a.group(look.group.get()).first().map(|p| (*p).clone())))
    });
    let menu = RwSignal::new(false);
    let none = RwSignal::new(String::new());
    let choices = Signal::derive(move || {
        let waiting = person.get().map_or(look.group.get(), |p| p.status) == Standing::Waiting;
        let lang = ui.lang.get();
        ["first_name", "full_name", "place"]
            .into_iter()
            .filter(|k| waiting || *k != "place")
            .map(|k| {
                (
                    k.to_string(),
                    t(lang, &format!("rs-name-{}", k.replace('_', "-")), None),
                )
            })
            .collect::<Vec<_>>()
    });
    let insert = Callback::new(move |k: String| {
        let token = shown(ui.lang.get_untracked(), &format!("{{{k}}}"));
        // Where the cursor was, counted in UTF-16 as the browser does; else at the end.
        let at = document()
            .query_selector(".rs-message textarea")
            .ok()
            .flatten()
            .and_then(|e| {
                use wasm_bindgen::JsCast;
                e.dyn_into::<web_sys::HtmlTextAreaElement>().ok()
            })
            .and_then(|e| e.selection_end().ok().flatten());
        look.body.update(|b| {
            let mut units = 0;
            let i = at
                .and_then(|at| {
                    b.char_indices()
                        .find(|(_, c)| {
                            let here = units >= at;
                            units += c.len_utf16() as u32;
                            here
                        })
                        .map(|(i, _)| i)
                })
                .unwrap_or(b.len());
            b.insert_str(i, &token);
        });
    });
    let frozen =
        Signal::derive(move || still.get() || !may.get() || person.get().is_some_and(|p| p.told));
    let message = move || {
        let previewing = look.preview.get();
        let Some(p) = example.get().filter(|_| previewing) else {
            return view! {
                <TextField label=tr("rs-subject") value=look.subject disabled=frozen />
                <TextArea label=tr("rs-message") value=look.body disabled=frozen />
            }
            .into_any();
        };
        let read = |s: String| filled(&kept_fields(&s), &p);
        view! {
            <div class="rs-read list-card">
                <h3 class="t-body-strong" dir="auto">{read(look.subject.get())}</h3>
                <p class="t-body" dir="auto">{read(look.body.get())}</p>
            </div>
        }
        .into_any()
    };
    let tools = move || {
        let lang = ui.lang.get();
        let mut a = FluentArgs::new();
        let who = example.get();
        a.set(
            "name",
            who.as_ref()
                .map(|p| first_name(&p.name).to_string())
                .unwrap_or_default(),
        );
        let previewing = look.preview.get();
        let own = person.get().filter(|p| p.own.is_some() && !p.told);
        let words = if previewing {
            t(lang, "rs-write", None)
        } else if phone {
            t(lang, "rs-preview-short", None)
        } else {
            t(lang, "rs-preview", Some(&a))
        };
        view! {
            <div class="apl-actions">
                {(!previewing && !frozen.get()).then(|| view! {
                    <span class="menu-anchor">
                        <Button label=tr("rs-insert") kind=ButtonKind::Secondary
                            on_click=Callback::new(move |()| menu.update(|m| *m = !*m)) />
                        <ChoiceMenu title=tr("rs-insert") options=choices value=none open=menu
                            phone=Signal::stored(phone) on_pick=insert />
                    </span>
                })}
                {who.is_some().then(|| view! {
                    <Button label=words kind=ButtonKind::Quiet
                        on_click=Callback::new(move |()| look.preview.update(|p| *p = !*p)) />
                })}
                {own.filter(|_| !frozen.get()).map(|p| view! {
                    <Button label=t(lang, "rs-use-group", None) kind=ButtonKind::Quiet
                        on_click=Callback::new(move |()| acts.on_group_message.run(p.id.clone())) />
                })}
            </div>
        }
    };
    let save_off = Signal::derive(move || frozen.get() || !changed.get() || empty());

    if phone {
        return view! {
            <div class="ct rs ct-phone">
                {move || if to.get().is_some() {
                    view! {
                        <div class="auth-nav give-nav ct-nav">
                            <IconButton icon=Icon::Back label=tr("go-back") on_click=Callback::new(move |_| { acts.on_save.run(()); look.to.set(None); }) />
                        </div>
                        <div class="ct-page rs-message">
                            <h1 class="t-large-title" dir="auto">{title}</h1>
                            {banner_now}
                            <p class="apl-sub rs-sub t-body">{about}</p>
                            {message}
                            {tools}
                            <div class="ct-form-bar apl-bar">
                                <Button label=tr("rs-save") busy=look.saving disabled=save_off on_click=acts.on_save />
                            </div>
                        </div>
                    }
                    .into_any()
                } else {
                    view! {
                        <div class="auth-nav give-nav ct-nav">
                            <IconButton icon=Icon::Back label=tr("go-back") on_click=acts.on_back />
                        </div>
                        <div class="ct-page">
                            <h1 class="t-large-title">{tr("rs-title")}</h1>
                            {line}
                            {note_offline}
                            {banner_now}
                            {list}
                            {move || (all.with(|a| !a.people.is_empty()) && may.get()).then(|| view! {
                                <div class="ct-form-bar apl-bar">{send}</div>
                            })}
                        </div>
                    }
                    .into_any()
                }}
            </div>
        }
        .into_any();
    }
    view! {
        <div class="ct rs pc-main">
            <section class="rs-list">
                <div class="rs-top">
                    <IconButton icon=Icon::Back label=tr("go-back") on_click=acts.on_back />
                    <h1 class="t-title">{tr("rs-title")}</h1>
                </div>
                {line}
                {note_offline}
                {banner_now}
                {list}
            </section>
            {move || (all.with(|a| !a.people.is_empty())).then(|| view! {
                <section class="rs-message" aria-label=title>
                    <h2 class="t-headline" dir="auto">{title}</h2>
                    <p class="apl-sub rs-sub t-body">{about}</p>
                    {message}
                    {tools}
                    <Show when=move || changed.get() && !frozen.get()>
                        <div class="apl-actions">
                            <Button label=tr("rs-save") kind=ButtonKind::Secondary busy=look.saving disabled=save_off
                                on_click=acts.on_save />
                        </div>
                    </Show>
                </section>
            })}
        </div>
    }
    .into_any()
}

/// `#results-*`: what Figma draws, 45 decided for 24 seats.
#[cfg(debug_assertions)]
#[component]
pub fn ResultsPreview(state: String) -> impl IntoView {
    use crate::screens::shell::{PcShell, Tool, use_pc};
    use wameedh_supa::results::{Emails, FirstSession};
    let ui = expect_context::<Ui>();
    let pc = use_pc().get_untracked();
    let lang = ui.lang.get_untracked();
    let n = |en: &str, fr: &str, ar: &str| {
        match lang {
            Lang::En => en,
            Lang::Fr => fr,
            Lang::Ar => ar,
        }
        .to_string()
    };
    let is = |s: &str| state == s;
    let told = matches!(state.as_str(), "sending" | "sent" | "failed" | "limit");
    let mut people = Vec::new();
    let mut add = |name: String, status: Standing, level: &str, group: &str| {
        let place = (status == Standing::Waiting).then(|| {
            people
                .iter()
                .filter(|p: &&Decided| p.status == Standing::Waiting)
                .count() as u32
                + 1
        });
        people.push(Decided {
            id: format!("p{}", people.len()),
            name,
            status,
            level: Some(level.into()),
            group: (!group.is_empty()).then(|| group.into()),
            place,
            told,
            message: None,
            own: None,
        })
    };
    let more = n("Applicant", "Candidat", "مترشح");
    for (en, ar, l, g) in [
        ("Amina Belkacem", "أمينة بلقاسم", "L3", "2"),
        ("Rayan Boudiaf", "ريان بوضياف", "L3", "1"),
        ("Sara Meziane", "سارة مزيان", "L1", "4"),
        ("Nour Hamidi", "نور حميدي", "L2", "3"),
        ("Rania Saidi", "رانيا سعيدي", "M1", ""),
    ] {
        add(n(en, en, ar), Standing::Accepted, l, g);
    }
    for i in 6..=18 {
        add(format!("{more} {i}"), Standing::Accepted, "L2", "1");
    }
    add(
        n("Karim Ait Ali", "Karim Ait Ali", "كريم آيت علي"),
        Standing::Waiting,
        "L2",
        "1",
    );
    add(
        n("Lina Haddad", "Lina Haddad", "لينا حداد"),
        Standing::Waiting,
        "L2",
        "1",
    );
    for i in 21..=24 {
        add(format!("{more} {i}"), Standing::Waiting, "L2", "1");
    }
    add(
        n("Yanis Amrani", "Yanis Amrani", "يانيس عمراني"),
        Standing::Declined,
        "L2",
        "2",
    );
    add(
        n("Omar Bensaid", "Omar Bensaid", "عمر بن سعيد"),
        Standing::Declined,
        "L1",
        "1",
    );
    for i in 27..=45 {
        add(format!("{more} {i}"), Standing::Declined, "L1", "1");
    }
    let name = n("Embedded Systems", "Systèmes embarqués", "الأنظمة المدمجة");
    people[0].own = Some(Message {
        subject: n(
            "You’re in: Embedded Systems",
            "Tu es pris : Systèmes embarqués",
            "أنت مقبول: الأنظمة المدمجة",
        ),
        body: n(
            "Hello Amina,\n\nYou’re accepted to Embedded Systems, and the team would like you to help Rayan’s group with the soldering on day 2. Your ticket is in the app; show it at the door on Sun 14 Dec, 10:00, room B12.\n\nSee you there,\nThe Wameedh workshops team",
            "Bonjour Amina,\n\nTu es pris à Systèmes embarqués, et l’équipe aimerait que tu aides le groupe de Rayan pour la soudure le jour 2.\n\nÀ bientôt,\nL’équipe des ateliers de Wameedh",
            "مرحبًا أمينة،\n\nتم قبولك في الأنظمة المدمجة، ويودّ الفريق أن تساعد فوج ريان في اللحام في اليوم 2.\n\nنراك هناك،\nفريق ورشات وميض",
        ),
    });
    if is("empty") {
        people.clear();
    }
    let all = All {
        id: "w".into(),
        name,
        seats: Some(24),
        hold: !is("nothold"),
        may_send: !is("view"),
        applied: 61,
        first: Some(FirstSession {
            day: "2026-12-14".into(),
            starts: Some("10:00".into()),
            room: Some("B12".into()),
        }),
        emails: match state.as_str() {
            "failed" => Emails {
                sent: 42,
                failed: 3,
                ..Default::default()
            },
            "limit" => Emails {
                sent: 480,
                later: 20,
                ..Default::default()
            },
            "rest" => Emails {
                sent: 31,
                waiting: 14,
                ..Default::default()
            },
            "sent" => Emails {
                sent: 45,
                ..Default::default()
            },
            _ => Emails::default(),
        },
        messages: HashMap::new(),
        people,
    };
    let look = Look::new();
    match state.as_str() {
        "waiting" => look.group.set(Standing::Waiting),
        "declined" => look.group.set(Standing::Declined),
        "own" => look.to.set(Some(To::One("p0".into()))),
        "message" => look.to.set(Some(To::Group(Standing::Accepted))),
        "preview" => {
            look.to.set(Some(To::Group(Standing::Accepted)));
            look.preview.set(true);
        }
        "sending" => look.sending.set(Some((31, 45))),
        "sent" => look.sent.set(Some(45)),
        "notsent" => look.failed.set(Some(("rs-not-sent", "D-503".into()))),
        "notsaved" => {
            look.to.set(Some(To::Group(Standing::Accepted)));
            look.failed.set(Some(("rs-not-saved", "D-503".into())));
        }
        _ => {}
    }
    let now: ResultsState = match state.as_str() {
        "loading" => Load::Loading,
        "error" => Load::Error("D-503".into()),
        _ => Load::Ready(all),
    };
    let nothing = Callback::new(|()| ());
    let acts = Acts {
        on_hold: Callback::new(|_| ()),
        on_save: nothing,
        on_group_message: Callback::new(|_| ()),
        on_send: Callback::new(|_| ()),
        on_again: nothing,
        on_rest: nothing,
        on_retry: nothing,
        on_back: nothing,
    };
    let screen = view! {
        <ResultsPage state=Signal::stored(now) look=look acts=acts offline=Signal::stored(is("offline"))
            loaded_at=Signal::stored(Some("09:40".to_string())) phone=!pc />
    };
    if !pc {
        return screen.into_any();
    }
    view! {
        <PcShell expanded=RwSignal::new(true)
            tools=Signal::stored(vec![Tool::WorkshopManagement, Tool::CheckIn])
            selected=RwSignal::new("workshop-management")>
            {screen}
        </PcShell>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fields_in_every_language() {
        for lang in [Lang::En, Lang::Fr, Lang::Ar] {
            let kept = "Hi {first_name}, {full_name}, {place}.";
            assert_eq!(kept_fields(&shown(lang, kept)), kept);
        }
    }

    #[test]
    fn filled_in_once() {
        let p = Decided {
            name: "Amina {place} Belkacem".into(),
            place: Some(2),
            ..Default::default()
        };
        assert_eq!(
            filled("{first_name}: {full_name}, {place} {other}", &p),
            "Amina: Amina {place} Belkacem, 2 {other}"
        );
    }

    #[test]
    fn the_usual_words() {
        let mut all = All {
            name: "Embedded Systems".into(),
            seats: Some(24),
            applied: 61,
            ..Default::default()
        };
        let m = group_message(Lang::En, &all, Standing::Declined);
        assert!(
            m.body
                .starts_with("Hello {first_name},\n\nWe had 61 applications for 24 seats")
        );
        // Seats left over: nobody is told there weren't enough.
        all.applied = 10;
        assert!(
            !group_message(Lang::En, &all, Standing::Declined)
                .body
                .contains("24")
        );
        for lang in [Lang::En, Lang::Fr, Lang::Ar] {
            for (_, m) in every_message(lang, &all) {
                assert!((1..=160).contains(&m.subject.chars().count()));
                assert!(!m.body.contains('\u{2068}'));
            }
        }
    }
}
