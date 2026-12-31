//! A ticket (P7.03: phone 279:31972, PC 286:32855): what it asks, who has it and the
//! conversation, with a reply at the foot. Someone who only sees it in Club tickets can join
//! or offer to help (P7.12, 289:35623).

use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::contacts::Reader;
use wameedh_supa::tasks::{Entry, Page, Part, Status, TaskFile, Who};

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, Checkbox, ChoiceMenu, IconButton, ListCard, ListRow, RichRead, RowEnd,
    Sheet, SkeletonCard, SkeletonRow, StateBlock,
};
use crate::i18n::{Sentences, t};
use crate::icons::{Icon, IconView};
use crate::screens::contact_form::{Picker, ShareSheet};
use crate::screens::contacts::{Avatar, comma, not_loaded, whole};
use crate::screens::ticket_files::{FileNote, FileRows, Files, SendFile, size};
use crate::screens::ticket_words::{args, day_said, event, first_name, is_note, opener, to_phrase};
use crate::shared::load::Load;
use crate::shared::names::PersonName;

pub type TicketState = Load<Page>;

/// What is being done in the ticket open.
#[derive(Clone, Copy)]
pub struct Talk {
    pub body: RwSignal<String>,
    pub files: Files,
    /// The album of Media that goes with it, by its id.
    pub album: RwSignal<String>,
    pub sending: RwSignal<bool>,
    pub failed: RwSignal<Option<String>>,
    /// Send was pressed with no connection, or a file still going: it goes once it can.
    pub waits: RwSignal<bool>,
    /// The button that waits for its answer.
    pub busy: RwSignal<Option<&'static str>>,
    pub act_failed: RwSignal<Option<String>>,
    pub status_open: RwSignal<bool>,
    pub delete_open: RwSignal<bool>,
    pub people_open: RwSignal<bool>,
    pub picker: Picker,
}

impl Talk {
    pub fn new() -> Self {
        Self {
            body: RwSignal::new(String::new()),
            files: Files::new(),
            album: RwSignal::new(String::new()),
            sending: RwSignal::new(false),
            failed: RwSignal::new(None),
            waits: RwSignal::new(false),
            busy: RwSignal::new(None),
            act_failed: RwSignal::new(None),
            status_open: RwSignal::new(false),
            delete_open: RwSignal::new(false),
            people_open: RwSignal::new(false),
            picker: Picker::new(),
        }
    }

    /// Another ticket is open: nothing written for the last one stays.
    pub fn clear(&self) {
        self.body.set(String::new());
        self.album.set(String::new());
        self.files.empty(false);
        for s in [
            self.sending,
            self.waits,
            self.status_open,
            self.delete_open,
            self.people_open,
            self.picker.open,
        ] {
            s.set(false);
        }
        self.failed.set(None);
        self.busy.set(None);
        self.act_failed.set(None);
    }
}

#[derive(Clone, Copy)]
pub struct Acts {
    pub back: Callback<()>,
    pub retry: Callback<()>,
    /// `take`, `leave`, `follow` and the rest, as the database names them.
    pub does: Callback<&'static str>,
    pub status: Callback<Status>,
    pub reply: Callback<()>,
    pub send_file: SendFile,
    pub open_file: Callback<TaskFile>,
    pub tick: Callback<(String, usize, bool)>,
    pub add_people: Callback<Vec<Reader>>,
    pub edit: Callback<Page>,
    pub delete: Callback<()>,
    /// What it is about: a workshop, or an album of Media.
    pub about: Callback<(String, String)>,
}

pub fn status_name(lang: Lang, s: Status) -> String {
    let key = match s {
        Status::Todo => "tkt-todo",
        Status::Doing => "tkt-doing",
        Status::Done => "tkt-done",
    };
    t(lang, key, None)
}

/// "Abdallah Attia to the Media team. Opened Tue 8 Dec".
fn head_line(lang: Lang, p: &Page, today: Day) -> String {
    let day = day_said(lang, &p.opened_on, today);
    if is_note(&p.row) {
        return t(lang, "tkt-note-on", Some(&args([("day", day.into())])));
    }
    let to = to_phrase(lang, &p.row).unwrap_or_default();
    if p.letter.is_some() {
        let a = args([("to", to.into()), ("day", day.into())]);
        return t(lang, "tkt-letter-to", Some(&a));
    }
    let a = args([
        ("name", opener(lang, &p.row).into()),
        ("to", to.into()),
        ("day", day.into()),
    ]);
    t(lang, "tkt-from-to", Some(&a))
}

fn names(lang: Lang, all: &[Who], me: &str) -> String {
    all.iter()
        .map(|w| {
            if w.id == me {
                t(lang, "tkt-you", None)
            } else if all.len() == 1 {
                w.name.clone()
            } else {
                first_name(&w.name)
            }
        })
        .collect::<Vec<_>>()
        .join(comma(lang))
}

fn stamp(lang: Lang, e: &Entry, today: Day) -> String {
    format!("{}{}{}", day_said(lang, &e.day, today), comma(lang), e.time)
}

/// What went wrong, with its code.
pub fn failure(lang: Lang, key: &'static str, code: Option<String>) -> Option<impl IntoView> {
    let a = args([("code", whole(&code?).into())]);
    Some(view! {
        <p class="form-message form-message-error t-label-regular" role="alert">
            <IconView icon=Icon::Alert size=18 />
            <span>{t(lang, key, Some(&a))}</span>
        </p>
    })
}

fn file_row(lang: Lang, f: TaskFile, acts: Acts) -> impl IntoView {
    let caption = size(lang, f.size);
    let name = f.name.clone();
    view! {
        <ListRow title=name caption=caption end=RowEnd::Chevron
            on_click=Callback::new(move |_| acts.open_file.run(f.clone())) />
    }
}

/// A file or an album of Media as one row: what it is, and how much of it there is.
fn opened_row(lang: Lang, p: Part, acts: Acts) -> Option<AnyView> {
    if p.kind == "file" {
        return Some(file_row(lang, p.of?, acts).into_any());
    }
    Some(album_row(lang, p.album, p.name, p.pictures, acts).into_any())
}

fn album_row(
    lang: Lang,
    id: String,
    name: String,
    pictures: Option<u32>,
    acts: Acts,
) -> impl IntoView {
    let caption = match pictures {
        Some(n) if n > 0 => t(lang, "md-pictures", Some(&args([("n", n.into())]))),
        _ => t(lang, "tkt-album", None),
    };
    view! {
        <ListRow title=name caption=caption end=RowEnd::Chevron
            on_click=Callback::new(move |_| acts.about.run(("album".into(), id.clone()))) />
    }
}

/// Every part in order; files and albums one after the other share a card (279:31972).
fn parts(
    lang: Lang,
    all: &[Part],
    on: bool,
    offline: Signal<bool>,
    today: Day,
    acts: Acts,
) -> Vec<AnyView> {
    let joins = |p: &Part| p.label.trim().is_empty() && (p.kind == "file" || p.kind == "pictures");
    let mut out = Vec::new();
    for run in all.chunk_by(|a, b| joins(a) && joins(b)) {
        if joins(&run[0]) {
            let rows: Vec<_> = run
                .iter()
                .filter_map(|p| opened_row(lang, p.clone(), acts))
                .collect();
            if !rows.is_empty() {
                out.push(view! { <ListCard>{rows}</ListCard> }.into_any());
            }
        } else {
            out.extend(
                run.iter()
                    .filter_map(|p| part(lang, p.clone(), on, offline, today, acts)),
            );
        }
    }
    out
}

/// A part as whoever wrote it added it; one left empty shows nothing.
fn part(
    lang: Lang,
    p: Part,
    on: bool,
    offline: Signal<bool>,
    today: Day,
    acts: Acts,
) -> Option<AnyView> {
    let label = (!p.label.trim().is_empty())
        .then(|| view! { <h2 class="t-label tkt-part-name"><bdi>{p.label.clone()}</bdi></h2> });
    let body = match p.kind.as_str() {
        "text" => {
            let said = p.blocks();
            if said.is_empty() {
                return None;
            }
            view! { <div class="tkt-words"><RichRead blocks=said files=None /></div> }.into_any()
        }
        "checklist" | "choices" => {
            let one = p.kind == "choices";
            let id = p.id.clone();
            let items = p
                .items
                .into_iter()
                .enumerate()
                .map(|(i, x)| {
                    let ticked = RwSignal::new(x.on);
                    let id = id.clone();
                    let was = StoredValue::new(x.on);
                    Effect::new(move |_| {
                        let now = ticked.get();
                        if now != was.get_value() {
                            was.set_value(now);
                            acts.tick.run((id.clone(), i, now));
                        }
                    });
                    view! {
                        <li class="tkt-check" class:tkt-choice=one>
                            <Checkbox checked=ticked label=x.text.clone() disabled=Signal::derive(move || !on || offline.get()) />
                            <span class="t-body"><bdi>{x.text}</bdi></span>
                        </li>
                    }
                })
                .collect_view();
            view! { <ul class="tkt-checks">{items}</ul> }.into_any()
        }
        "date" if p.day.is_empty() => return None,
        "date" => view! { <p class="t-body tkt-said">{day_said(lang, &p.day, today)}</p> }.into_any(),
        "link" => {
            let shown = p.url.trim_start_matches("https://").trim_start_matches("http://").trim_end_matches('/').to_string();
            view! { <a class="t-body tkt-link" href=p.url target="_blank" rel="noopener noreferrer" dir="ltr">{shown}</a> }.into_any()
        }
        "person" => view! {
            <p class="tkt-person"><Avatar name=p.name.clone() class="ct-avatar-small" /><span class="t-body"><bdi>{p.name}</bdi></span></p>
        }
        .into_any(),
        "pictures" => {
            view! { <ListCard>{opened_row(lang, p, acts)}</ListCard> }.into_any()
        }
        "file" => {
            let row = opened_row(lang, p, acts)?;
            view! { <ListCard>{row}</ListCard> }.into_any()
        }
        _ => return None,
    };
    Some(view! { <section class="tkt-part">{label}{body}</section> }.into_any())
}

fn entry(lang: Lang, me: &str, e: Entry, today: Day, acts: Acts) -> AnyView {
    if e.kind != "reply" {
        let icon = match (e.kind.as_str(), e.status) {
            ("added", _) => Icon::Plus,
            ("status", Some(Status::Done)) => Icon::Check,
            ("status", _) => Icon::Clock,
            _ => Icon::Me,
        };
        let line = [event(lang, me, &e), stamp(lang, &e, today)].sentences();
        return view! { <li class="tkt-event t-caption"><IconView icon=icon size=14 /><span><bdi>{line}</bdi></span></li> }
            .into_any();
    }
    let who =
        e.by.as_ref()
            .map_or_else(|| t(lang, "tkt-someone", None), |b| b.name.clone());
    let said = match &e.by {
        Some(b) if b.id == me => t(lang, "tkt-you", None),
        _ => who.clone(),
    };
    // Their own words need no way to themselves.
    let writer = e.by.as_ref().filter(|b| b.id != me).map(|b| b.id.clone());
    let files = e.files.clone();
    let album = e.album.clone();
    view! {
        <li class="tkt-entry">
            <Avatar name=who class="tkt-small-face" />
            <div class="tkt-entry-text">
                <span class="t-caption tkt-entry-who"><PersonName id=writer name=said />{comma(lang)}{stamp(lang, &e, today)}</span>
                {e.body.map(|b| view! { <p class="t-body tkt-said" dir="auto">{b}</p> })}
                {(!files.is_empty() || album.is_some()).then(|| view! {
                    <ListCard>
                        {files.into_iter().map(|f| file_row(lang, f, acts)).collect_view()}
                        {album.map(|a| album_row(lang, a.id, a.name, a.pictures, acts))}
                    </ListCard>
                })}
            </div>
        </li>
    }
    .into_any()
}

/// The reply box (279:32250), or for one who isn't on it, the two ways to help.
#[component]
fn Foot(
    #[prop(into)] page: Signal<Option<Page>>,
    talk: Talk,
    acts: Acts,
    phone: bool,
    #[prop(into)] offline: Signal<bool>,
    #[prop(into)] albums: Signal<Vec<(String, String)>>,
    adding: RwSignal<bool>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    // What the + adds, once there is more than files to choose from.
    let choosing = RwSignal::new(false);
    let kinds = Signal::derive(move || {
        ["tkt-part-file", "tkt-part-pictures"]
            .map(|k| (k.to_string(), t(ui.lang.get(), k, None)))
            .to_vec()
    });
    let album_name = move || {
        let id = talk.album.get();
        albums.with(|l| l.iter().find(|(i, _)| *i == id).map(|(_, n)| n.clone()))
    };
    let input = NodeRef::<leptos::html::Input>::new();
    let pick = move |_| {
        let Some(i) = input.get_untracked() else {
            return;
        };
        if let Some(files) = i.files() {
            for f in (0..files.length()).filter_map(|n| files.get(n)) {
                talk.files.add(f, acts.send_file);
            }
        }
        // Picking the same file again must count as a change.
        i.set_value("");
    };
    let nothing = move || {
        talk.body.with(|b| b.trim().is_empty())
            && talk.files.list.with(Vec::is_empty)
            && talk.album.with(String::is_empty)
    };
    let send = Callback::new(move |_: ()| {
        if !untrack(nothing) && !talk.sending.get_untracked() {
            acts.reply.run(());
        }
    });
    let kind = Memo::new(move |_| {
        page.with(|p| {
            p.as_ref()
                .map(|p| (p.on, p.offered, p.row.status == Status::Done))
        })
    });
    move || {
        let (on, offered, done) = kind.get()?;
        if on {
            // Done, a phone only reads it (286:32786), a PC has room to answer (286:34758).
            return (!done || !phone).then(|| view! {
                <div class="tkt-foot-bar">
                    {move || failure(ui.lang.get(), "tkt-reply-failed", talk.failed.get())}
                    <FileNote files=talk.files on_send=acts.send_file />
                    <FileRows files=talk.files />
                    {move || album_name().map(|name| view! {
                        <ul class="tkt-files">
                            <li class="tkt-file">
                                <span class="t-body tkt-file-name"><bdi>{name}</bdi></span>
                                <Button label=tr("up-remove") kind=ButtonKind::Quiet on_click=Callback::new(move |_| talk.album.set(String::new())) />
                            </li>
                        </ul>
                    })}
                    <div class="tkt-write">
                        <span class="menu-anchor tkt-adds">
                            <IconButton icon=Icon::Plus label=tr("tkt-add-file")
                                on_click=Callback::new(move |_| if !albums.with_untracked(Vec::is_empty) {
                                    adding.update(|o| *o = !*o);
                                } else if let Some(i) = input.get_untracked() {
                                    i.click();
                                }) />
                            <ChoiceMenu title=tr("tkt-add-file") value=RwSignal::new(String::new()) open=adding
                                phone=Signal::stored(phone) options=kinds
                                on_pick=Callback::new(move |k: String| if k == "tkt-part-pictures" {
                                    choosing.set(true);
                                } else if let Some(i) = input.get_untracked() {
                                    i.click();
                                }) />
                            <ChoiceMenu title=tr("tkt-album") value=talk.album open=choosing phone=Signal::stored(phone)
                                options=albums search=tr("tkt-about-search") still=true />
                        </span>
                        <input type="file" hidden multiple node_ref=input on:change=pick />
                        <textarea class="tkt-reply t-body" rows="1" dir="auto" aria-label=tr("tkt-reply") placeholder=tr("tkt-reply")
                            prop:value=move || talk.body.get()
                            on:input=move |ev| talk.body.set(event_target_value(&ev))
                            on:keydown=move |ev| if ev.key() == "Enter" && (ev.ctrl_key() || ev.meta_key()) { ev.prevent_default(); send.run(()) }
                        ></textarea>
                        <IconButton icon=Icon::Send label=tr("tkt-send")
                            disabled=Signal::derive(move || nothing() || talk.sending.get() || talk.waits.get()) on_click=send />
                    </div>
                </div>
            }.into_any());
        }
        if done {
            return None;
        }
        let button = move |what: &'static str, label: &'static str, kind: ButtonKind| {
            view! {
                <Button label=tr(label) kind=kind disabled=offline
                    busy=Signal::derive(move || talk.busy.get() == Some(what))
                    on_click=Callback::new(move |_| acts.does.run(what)) />
            }
        };
        if offered {
            let who = page.with_untracked(|p| p.as_ref().and_then(|p| p.row.by.clone()));
            let line = move || {
                let lang = ui.lang.get();
                match &who {
                    Some(w) => t(
                        lang,
                        "tkt-offered-line",
                        Some(&args([("name", first_name(&w.name).into())])),
                    ),
                    None => t(lang, "tkt-offered-app", None),
                }
            };
            return Some(
                view! {
                    <div class="tkt-foot-bar tkt-ways">
                        <p class="t-caption">{line}</p>
                        {button("withdraw", "tkt-withdraw", ButtonKind::Quiet)}
                    </div>
                }
                .into_any(),
            );
        }
        Some(
            view! {
                <div class="tkt-foot-bar tkt-ways tkt-ways-two">
                    {button("join", "tkt-join", ButtonKind::Secondary)}
                    {button("offer", "tkt-offer", ButtonKind::Primary)}
                </div>
            }
            .into_any(),
        )
    }
}

#[component]
pub fn Ticket(
    #[prop(into)] state: Signal<TicketState>,
    talk: Talk,
    acts: Acts,
    today: Day,
    phone: bool,
    #[prop(into)] me: Signal<String>,
    #[prop(into)] offline: Signal<bool>,
    /// (id, name) of Media's albums the reader can put in a reply.
    #[prop(into)]
    albums: Signal<Vec<(String, String)>>,
    /// The options open (debug addresses).
    #[prop(optional)]
    more_start: bool,
    /// What a reply can add, open (debug addresses).
    #[prop(optional)]
    add_start: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let page = Memo::new(move |_| {
        state.with(|s| match s {
            Load::Ready(p) => Some(p.clone()),
            _ => None,
        })
    });
    let options = RwSignal::new(more_start);
    let adding = RwSignal::new(add_start);
    let picked = Callback::new(move |k: &'static str| {
        let Some(p) = page.get_untracked() else {
            return;
        };
        match k {
            "ct-edit" => acts.edit.run(p),
            "tkt-add-people" => talk.picker.start(Vec::new()),
            "tkt-take" => acts.does.run("take"),
            "tkt-follow" => acts.does.run("follow"),
            "tkt-unfollow" => acts.does.run("unfollow"),
            "tkt-leave" => acts.does.run("leave"),
            _ => {
                talk.act_failed.set(None);
                talk.delete_open.set(true);
            }
        }
    });
    let busy = move |what: &'static str| Signal::derive(move || talk.busy.get() == Some(what));

    // Following and Shown in Club tickets: a switch that asks the server.
    let switch = move |is: bool, label: &'static str, on: &'static str, off: &'static str| {
        let value = RwSignal::new(is);
        let was = StoredValue::new(is);
        Effect::new(move |_| {
            let now = value.get();
            if now != was.get_value() {
                was.set_value(now);
                acts.does.run(if now { on } else { off });
            }
        });
        view! { <ListRow title=tr(label) end=RowEnd::Switch(value) /> }
    };

    let more = move || {
        let p = page.get()?;
        let lang = ui.lang.get();
        let note = is_note(&p.row);
        let mine = p.taken.iter().any(|w| w.id == me.get());
        let done = p.row.status == Status::Done;
        let choices: Vec<&'static str> = [
            ("ct-edit", p.runs),
            ("tkt-add-people", p.on && !note),
            // Somebody has it already: another can still take it with them.
            (
                "tkt-take",
                p.may_take && !mine && !done && !p.taken.is_empty(),
            ),
            (
                if p.follows {
                    "tkt-unfollow"
                } else {
                    "tkt-follow"
                },
                !note,
            ),
            ("tkt-leave", mine),
            ("ct-delete", p.runs),
        ]
        .into_iter()
        .filter(|c| c.1)
        .map(|(k, _)| k)
        .collect();
        if choices.is_empty() {
            return None;
        }
        let title = p.row.title.clone();
        let label = t(
            lang,
            "pq-more",
            Some(&args([("name", title.clone().into())])),
        );
        let runs = p.runs;
        let button = view! {
            <IconButton icon=Icon::More label=label disabled=offline
                on_click=Callback::new(move |_| options.update(|o| *o = !*o)) />
        };
        if phone {
            // Rows in cards, Delete in its own (279:32801).
            let line = move |k: &'static str| {
                view! {
                    <ListRow title=tr(k) end=RowEnd::Chevron on_click=Callback::new(move |_| { options.set(false); picked.run(k); }) />
                }
            };
            let shown = StoredValue::new((runs && !note).then_some(p.shown));
            let first = StoredValue::new(
                choices
                    .iter()
                    .copied()
                    .filter(|k| *k != "ct-delete")
                    .collect::<Vec<_>>(),
            );
            return Some(
                view! {
                    {button}
                    <Sheet open=options title=Signal::stored(title) form=true>
                        <div class="ct-sheet">
                            <ListCard>
                                {first.get_value().into_iter().map(|k| view! {
                                    // After the people, as on PC.
                                    {(matches!(k, "tkt-follow" | "tkt-unfollow")).then(|| shown.get_value().map(|is| switch(is, "tkt-shown", "show", "hide")))}
                                    {line(k)}
                                }).collect_view()}
                            </ListCard>
                            {runs.then(|| view! {
                                <ListCard>
                                    <ListRow title=tr("ct-delete") destructive=true end=RowEnd::Nothing
                                        on_click=Callback::new(move |_| { options.set(false); picked.run("ct-delete"); }) />
                                </ListCard>
                                <p class="t-caption tkt-quiet">{tr("tkt-who-edits")}</p>
                            })}
                        </div>
                    </Sheet>
                }
                .into_any(),
            );
        }
        let said = choices.iter().map(|k| (k.to_string(), t(lang, k, None)));
        let said = Signal::stored(said.collect::<Vec<_>>());
        let pick = Callback::new(move |k: String| {
            if let Some(k) = choices.iter().find(|c| **c == k) {
                picked.run(k);
            }
        });
        Some(
            view! {
                <span class="menu-anchor wo-more ct-more" class:tkt-more-runs=runs>
                    {button}
                    <ChoiceMenu title=title value=RwSignal::new(String::new()) open=options
                        phone=Signal::stored(false) options=said on_pick=pick />
                </span>
            }
            .into_any(),
        )
    };

    let facts = move |p: &Page| {
        let lang = ui.lang.get();
        let note = is_note(&p.row);
        let value = |k: &'static str, v: String| view! { <ListRow title=tr(k) end=RowEnd::Value(Signal::stored(v)) /> };
        let from = p.letter.as_ref().map(|l| {
            let org = (!l.organisation.trim().is_empty())
                .then(|| format!("{}{}", comma(lang), l.organisation));
            let who = format!("{}{}", l.name, org.unwrap_or_default());
            view! {
                {value("tkt-from", who)}
                {value("tkt-email", format!("\u{2066}{}\u{2069}", l.email))}
            }
        });
        let due = p.row.due.as_ref().map(|d| {
            let mut said = day_said(lang, d, today);
            if let Some(at) = &p.row.due_time {
                said = format!("{said}{}{at}", comma(lang));
            }
            value("tkt-due", said)
        });
        let status = status_name(lang, p.row.status);
        let status = if p.on {
            view! {
                <ListRow title=tr("tkt-status") caption=status end=RowEnd::Chevron
                    on_click=Callback::new(move |_| if !offline.get_untracked() { talk.status_open.set(true) }) />
            }
            .into_any()
        } else {
            value("tkt-status", status).into_any()
        };
        // Taking one is for a team's: to one person, it is theirs.
        let team = p.row.to.iter().any(|x| x.title.is_some());
        let taken = (team || !p.taken.is_empty()).then(|| {
            let who = if p.taken.is_empty() {
                t(lang, "tkt-nobody", None)
            } else {
                names(lang, &p.taken, &me.get())
            };
            value("tkt-taken", who)
        });
        let follows =
            (p.on && !note).then(|| switch(p.follows, "tkt-following", "follow", "unfollow"));
        let about = p.about.clone().map(|a| {
            if a.closed {
                return value("tkt-about", a.name).into_any();
            }
            let open = (a.kind.clone(), a.id.clone());
            view! {
                <ListRow title=tr("tkt-about") caption=a.name end=RowEnd::Chevron
                    on_click=Callback::new(move |_| acts.about.run(open.clone())) />
            }
            .into_any()
        });
        view! { <ListCard>{from}{due}{status}{taken}{about}{follows}</ListCard> }
    };
    let take = move |p: &Page| {
        (p.may_take && p.taken.is_empty() && p.row.status != Status::Done).then(|| view! {
            <Button label=tr("tkt-take") kind=ButtonKind::Secondary disabled=offline busy=busy("take")
                on_click=Callback::new(move |_| acts.does.run("take")) />
        })
    };
    let people = move |p: &Page| {
        let lang = ui.lang.get();
        let note = is_note(&p.row);
        (p.on && !note).then(|| {
            let who = names(lang, &p.people, "");
            let shown = (p.runs && !phone).then(|| switch(p.shown, "tkt-shown", "show", "hide"));
            view! {
                <ListCard>
                    <ListRow title=tr("tkt-people") caption=who end=RowEnd::Chevron
                        on_click=Callback::new(move |_| talk.people_open.set(true)) />
                    {shown}
                </ListCard>
            }
        })
    };
    let asks = move |p: &Page| {
        let lang = ui.lang.get();
        let parts = parts(lang, &p.parts, p.on, offline, today, acts);
        let letter = p.letter.clone().map(|l| {
            let name = first_name(&l.name);
            let title = p.row.title.clone();
            let href = format!("mailto:{}?subject={}", l.email, String::from(js_sys::encode_uri_component(&title)));
            view! {
                <a class="btn btn-secondary t-label tkt-mail" href=href>
                    <span class="btn-face">{t(lang, "tkt-answer", Some(&args([("name", name.clone().into())])))}</span>
                </a>
                <p class="t-caption tkt-quiet">{t(lang, "tkt-no-account", Some(&args([("name", name.into())])))}</p>
            }
        });
        view! {
            {(!p.blocks().is_empty()).then(|| view! { <div class="tkt-words"><RichRead blocks=p.blocks() files=None /></div> })}
            {parts}
            {letter}
        }
    };
    let talked = move |p: &Page| {
        let lang = ui.lang.get();
        let me = me.get();
        (!p.entries.is_empty()).then(|| view! {
            <section class="tkt-talk">
                <h2 class="t-label">{tr("tkt-conversation")}</h2>
                <ul class="tkt-entries">
                    {p.entries.iter().map(|e| entry(lang, &me, e.clone(), today, acts)).collect_view()}
                </ul>
            </section>
        })
    };
    let done_line = move |p: &Page| {
        (p.row.status == Status::Done).then(|| {
            let lang = ui.lang.get();
            let day = p.row.done.as_deref().map(|d| day_said(lang, d, today)).unwrap_or_default();
            view! {
                <div class="tkt-done">
                    <span class="t-body-strong">{t(lang, "tkt-done-on", Some(&args([("day", day.into())])))}</span>
                    {p.on.then(|| view! {
                        <Button label=tr("tkt-again") kind=ButtonKind::Quiet disabled=offline busy=busy("status")
                            on_click=Callback::new(move |_| acts.status.run(Status::Todo)) />
                    })}
                </div>
            }
        })
    };
    let top = move |p: &Page| {
        let lang = ui.lang.get();
        // Said where others would be there to read it: not on a note, which is one's own.
        let private = !p.shown && !is_note(&p.row) && p.letter.is_none();
        view! {
            <h1 class="t-title tkt-name" dir="auto">{p.row.title.clone()}</h1>
            <p class="t-caption tkt-quiet">{head_line(lang, p, today)}</p>
            {private.then(|| view! {
                <p class="t-caption tkt-private"><IconView icon=Icon::Lock size=14 /><span>{tr("tkt-private")}</span></p>
            })}
            {failure(lang, "tkt-not-done", talk.act_failed.get().filter(|_| !talk.delete_open.get()))}
        }
    };

    let sheets = view! {
        <Sheet open=talk.status_open title=tr("tkt-status") form=true confirm_dialog=true>
            <div class="ct-sheet">
                <div class="tkt-options" role="radiogroup" aria-label=tr("tkt-status")>
                    {[Status::Todo, Status::Doing, Status::Done].into_iter().map(|s| {
                        let on = Signal::derive(move || page.with(|p| p.as_ref().is_some_and(|p| p.row.status == s)));
                        view! {
                            <button type="button" class="row row-button" role="radio" aria-checked=move || on.get().to_string()
                                on:click=move |_| { talk.status_open.set(false); if !on.get_untracked() { acts.status.run(s) } }>
                                <span class="row-text"><span class="row-title t-body">{move || status_name(ui.lang.get(), s)}</span></span>
                                {move || on.get().then(|| view! { <IconView icon=Icon::Check size=20 /> })}
                            </button>
                        }
                    }).collect_view()}
                </div>
                <p class="t-caption tkt-quiet">{tr("tkt-done-closes")}</p>
            </div>
        </Sheet>
        <Sheet open=talk.people_open title=tr("tkt-people") form=true wide=true>
            <div class="ct-sheet">
                {move || page.get().map(|p| {
                    let offers = p.offers.clone();
                    let person = |w: &Who| view! {
                        <li class="tkt-person"><Avatar name=w.name.clone() class="ct-avatar-tick" /><span class="t-body"><bdi>{w.name.clone()}</bdi></span></li>
                    };
                    view! {
                        <ul class="tkt-people">{p.people.iter().map(person).collect_view()}</ul>
                        {(!offers.is_empty()).then(|| view! {
                            <h3 class="t-label">{tr("tkt-offers")}</h3>
                            <ul class="tkt-people">{offers.iter().map(|w| {
                                let one = Reader { id: w.id.clone(), name: w.name.clone(), ..Reader::default() };
                                view! {
                                    <li class="tkt-person">
                                        <Avatar name=w.name.clone() class="ct-avatar-tick" />
                                        <span class="t-body"><bdi>{w.name.clone()}</bdi></span>
                                        <Button label=tr("ct-add") kind=ButtonKind::Quiet disabled=offline
                                            on_click=Callback::new(move |_| acts.add_people.run(vec![one.clone()])) />
                                    </li>
                                }
                            }).collect_view()}</ul>
                        })}
                    }
                })}
                <Button label=tr("tkt-add-people") kind=ButtonKind::Secondary disabled=offline
                    on_click=Callback::new(move |_| { talk.people_open.set(false); talk.picker.start(Vec::new()); }) />
            </div>
        </Sheet>
        <ShareSheet picker=talk.picker titles=Signal::stored(Vec::new()) on_done=acts.add_people heading="tkt-add-people" adds=true />
        <Sheet open=talk.delete_open title=tr("tkt-delete-ask") body=tr("tkt-delete-body") form=true confirm_dialog=true
            actions=Box::new(move || view! {
                <Button label=tr("tt-keep-it") kind=ButtonKind::Quiet disabled=busy("delete")
                    on_click=Callback::new(move |_| talk.delete_open.set(false)) />
                <Button label=tr("pq-delete") kind=ButtonKind::Destructive busy=busy("delete") on_click=acts.delete />
            }.into_any())>
            {move || failure(ui.lang.get(), "ct-not-deleted", talk.act_failed.get())}
        </Sheet>
    };

    let body = move || {
        match state.with(|s| match s {
            Load::Loading => Err(None),
            Load::Error(c) => Err(Some(c.clone())),
            Load::Ready(_) => Ok(()),
        }) {
            Err(None) => {
                return view! { <div class="tkt-loading" role="status" aria-label=tr("tkt-one-loading")><SkeletonCard />{(0..5).map(|_| view! { <SkeletonRow /> }).collect_view()}</div> }
                    .into_any();
            }
            Err(Some(code)) if code == "W-404" => {
                return view! {
                    <StateBlock icon=Icon::List title=tr("tkt-gone") body=tr("tkt-gone-body")
                        action=Box::new(move || view! {
                            <Button label=tr("tkt-gone-back") kind=ButtonKind::Secondary on_click=acts.back />
                        }.into_any()) />
                }
                .into_any();
            }
            Err(Some(code)) => return not_loaded(ui.lang.get(), "tkt-one-error", code, acts.retry),
            Ok(()) => {}
        }
        let Some(p) = page.get() else {
            return ().into_any();
        };
        let done = p.row.status == Status::Done;
        if phone {
            return view! {
                {top(&p)}
                {done_line(&p)}
                {(!done).then(|| view! { {facts(&p)}{take(&p)}{asks(&p)}{people(&p)} })}
                {talked(&p)}
            }
            .into_any();
        }
        view! {
            {top(&p)}
            <div class="tkt-two">
                <div class="tkt-asks">{asks(&p)}{talked(&p)}</div>
                <div class="tkt-side">{facts(&p)}{take(&p)}{people(&p)}</div>
            </div>
        }
        .into_any()
    };
    // The reply waits for the connection (279:32576).
    let waits = move || {
        (offline.get() && talk.waits.get()).then(|| {
            view! {
                <p class="offline-message t-label-regular" role="status">
                    <IconView icon=Icon::Offline size=18 /><span>{tr("tkt-reply-waits")}</span>
                </p>
            }
        })
    };
    if phone {
        return view! {
            <div class="auth-nav give-nav ct-nav">
                <IconButton icon=Icon::Back label=tr("go-back") on_click=acts.back />
                {more}
            </div>
            <div class="ct-page tkt-page">{waits}{body}</div>
            <Foot page=page talk=talk acts=acts phone=true offline=offline albums=albums adding=adding />
            {sheets}
        }
        .into_any();
    }
    let mark = move || {
        let done = page.with(|p| {
            p.as_ref()
                .filter(|p| p.on)
                .map(|p| p.row.status == Status::Done)
        })?;
        let (label, to) = match done {
            true => ("tkt-again", Status::Todo),
            false => ("tkt-mark", Status::Done),
        };
        Some(view! {
            <Button label=tr(label) kind=ButtonKind::Secondary disabled=offline busy=busy("status")
                on_click=Callback::new(move |_| acts.status.run(to)) />
        })
    };
    view! {
        <div class="tkt-pane-top">{mark}{more}</div>
        <div class="tkt-page">{waits}{body}</div>
        <Foot page=page talk=talk acts=acts phone=false offline=offline albums=albums adding=adding />
        {sheets}
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::*;
    use wameedh_supa::tasks::{Row, To};

    #[test]
    fn names_who_has_it() {
        let w = |id: &str, name: &str| Who {
            id: id.into(),
            name: name.into(),
        };
        let all = [
            w("a", "Abdallah Attia"),
            w("me", "Amina Belkacem"),
            w("r", "Rami Ziani"),
        ];
        assert_eq!(names(Lang::En, &all, "me"), "Abdallah, You, Rami");
        assert_eq!(names(Lang::En, &all[2..], "me"), "Rami Ziani");
    }

    #[test]
    fn the_line_under_the_title() {
        let today = Day {
            year: 2026,
            month: 12,
            day: 8,
        };
        let mut p = Page {
            row: Row {
                by: Some(Who {
                    id: "a".into(),
                    name: "Abdallah Attia".into(),
                }),
                to: vec![To {
                    title: Some("t".into()),
                    name: "Media team".into(),
                    builtin: Some("media_team".into()),
                    ..To::default()
                }],
                ..Row::default()
            },
            opened_on: "2026-12-08".into(),
            ..Page::default()
        };
        let said = |p: &Page| head_line(Lang::En, p, today).replace(['\u{2068}', '\u{2069}'], "");
        assert_eq!(
            said(&p),
            "Abdallah Attia to the Media team. Opened Tue 8 Dec"
        );
        p.row.to = vec![To {
            id: Some("a".into()),
            ..To::default()
        }];
        assert_eq!(said(&p), "Note to yourself. Tue 8 Dec");
    }
}
